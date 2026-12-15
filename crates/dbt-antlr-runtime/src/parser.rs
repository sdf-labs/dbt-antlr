//! Base parser implementation
use std::borrow::Cow;
use std::cell::Cell;
use std::fmt::{Debug, Formatter};
use std::marker::PhantomData;
use std::ops::{Deref, DerefMut};

use bit_set::BitSet;

use crate::arena::Arena;
use crate::atn::atn_config_set::{ATNConfigSet, MutableATNConfigSet};
use crate::atn::atn_simulator::{IATNSimulator, ParserATNSimulatorManager};
use crate::atn::parser_atn_simulator::ParserATNSimulator;
use crate::atn::prediction_mode::PredictionMode;
use crate::atn::ATN;
use crate::dfa::DFA;
use crate::error_listener::{ErrorListener, ErrorListenerSet};
use crate::error_strategy::{ErrorStrategy, ErrorStrategyDelegate};
use crate::errors::ANTLRError;
use crate::interval_set::IntervalSet;
use crate::recognizer::{Actions, Recognizer, RecognizerNode};
use crate::rule_context::{states_stack, RuleContext};
use crate::token::{OwningToken, Token, TOKEN_EOF};
use crate::token_factory::TokenFactory;
use crate::token_stream::TokenStream;
use crate::tree::{
    NodeInner as _, NodeKindType, ParseTreeListener, ParserRuleContextCommon, Tree as _, TreeNode,
};
use crate::utils::cell_update;
use crate::vocabulary::Vocabulary;

/// A type-erased parser. The error listeners of a parser get the parser as
/// this type.
pub type DynParser<'input, 'arena, TF> = dyn Parser<'input, 'arena, TF> + 'arena;

/// parser functionality required for `ParserATNSimulator` to work
///
/// This trait is dyn-compatible. The prediction and error recovery code of the
/// runtime gets the parser as a `dyn Parser`, so all parsers of a binary share
/// one copy of that code.
#[allow(missing_docs)]
pub trait Parser<'input, 'arena, TF>: Recognizer<'input, 'arena, TF::Tok>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
{
    fn get_arena(&self) -> &'arena Arena;

    fn get_interpreter(&self) -> &'arena ParserATNSimulator<'arena>;

    fn get_token_factory(&self) -> &TF;

    /// Current rule context, or `None` when the parser is not inside a rule.
    ///
    /// [crate::atn::parser_atn_simulator::ParserATNSimulator::adaptive_predict]
    /// reads the outer context through this accessor, and treats `None` as the
    /// empty context (invoking state -1, no parent).
    fn get_current_context(
        &self,
    ) -> Option<&'arena dyn crate::parser_rule_context::ParserRuleContext<'input, 'arena>>;

    /// Consumes the current token, and adds it to the current rule context.
    fn consume(
        &mut self,
        err_handler: &mut dyn ErrorStrategy<'input, 'arena, TF>,
    ) -> Result<(), ANTLRError>;
    /// Synchronizes the input with the subrule decision or loop state `state`
    /// when the current token cannot continue there.
    fn sync(&mut self, state: i32) -> Result<bool, ANTLRError>;

    /// Returns true if `precedence` is at least the precedence of the current
    /// left-recursive rule.
    fn precpred(&self, precedence: i32) -> bool;

    fn get_input_stream_mut(&mut self) -> &mut dyn TokenStream<'input, 'arena, TF>;
    fn get_input_stream(&self) -> &dyn TokenStream<'input, 'arena, TF>;
    fn get_current_token(&self) -> &'arena TF::Tok;

    /// Returns the tokens that can occur at the start state of the current rule.
    fn get_expected_tokens_at_rule_start<'a>(&'a self) -> Cow<'a, IntervalSet>;

    /// Returns the tokens that can occur at `state`.
    fn get_expected_tokens<'a>(&'a self, state: i32) -> Cow<'a, IntervalSet>;

    fn add_error_listener(
        &mut self,
        listener: Box<
            dyn ErrorListener<'input, 'arena, DynParser<'input, 'arena, TF>, TF::Tok> + 'input,
        >,
    );

    fn remove_error_listeners(&mut self);

    fn notify_error_listeners(
        &self,
        msg: String,
        offending_token: Option<isize>,
        err: Option<&ANTLRError>,
    );

    /// Sends [`ErrorListener::report_attempting_full_context`] to the error
    /// listeners.
    fn report_attempting_full_context<'sim>(
        &self,
        dfa: &DFA<'sim, ATNConfigSet<'sim>>,
        start_index: isize,
        stop_index: isize,
        conflicting_alts: &BitSet,
        configs: &ATNConfigSet,
    );

    /// Sends [`ErrorListener::report_context_sensitivity`] to the error
    /// listeners.
    fn report_context_sensitivity<'sim>(
        &self,
        dfa: &DFA<'sim, ATNConfigSet<'sim>>,
        start_index: isize,
        stop_index: isize,
        prediction: i32,
        configs: &MutableATNConfigSet,
    );

    /// Sends [`ErrorListener::report_ambiguity`] to the error listeners.
    #[allow(clippy::too_many_arguments)]
    fn report_ambiguity<'sim>(
        &self,
        dfa: &DFA<'sim, ATNConfigSet<'sim>>,
        start_index: isize,
        stop_index: isize,
        exact: bool,
        ambig_alts: &BitSet,
        configs: &MutableATNConfigSet,
    );

    fn is_expected_token(&self, symbol: i32) -> bool;

    /// The `(parent_ctx_ptr, call_sites)` pairs of the active neutral parses,
    /// outermost first.
    #[doc(hidden)]
    fn neutral_call_sites(&self) -> &[(*const (), &'static [i32])] {
        &[]
    }
    fn get_precedence(&self) -> i32;

    fn get_rule_invocation_stack(&self) -> Vec<String>;

    /// Returns this parser as a `dyn Parser`.
    ///
    /// Code that the compiler copies for each parser type must use this
    /// method to get a `dyn Parser`. Each code generation unit that converts
    /// a parser type to `dyn Parser` gets its own copy of the vtable and of
    /// the drop glue of that type.
    #[doc(hidden)]
    fn as_dyn_parser(&self) -> &(dyn Parser<'input, 'arena, TF> + '_);

    /// Returns this parser as a mutable `dyn Parser` (see
    /// [`Self::as_dyn_parser`]).
    #[doc(hidden)]
    fn as_dyn_parser_mut(&mut self) -> &mut (dyn Parser<'input, 'arena, TF> + '_);
}

#[inline(never)]
fn expected_tokens<'a, 'input, 'arena, TF>(
    parser: &'a (dyn Parser<'input, 'arena, TF> + '_),
    state: i32,
) -> Cow<'a, IntervalSet>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
{
    let ctx = parser.get_current_context().unwrap();
    parser
        .get_interpreter()
        .atn()
        .get_expected_tokens(state, states_stack(ctx))
}

#[inline(never)]
fn expected_tokens_at_rule_start<'a, 'input, 'arena, TF>(
    parser: &'a (dyn Parser<'input, 'arena, TF> + '_),
) -> Cow<'a, IntervalSet>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
{
    let ctx = parser.get_current_context().unwrap();
    let atn = parser.get_interpreter().atn();
    let state = atn.rule_to_start_state[ctx.get_rule_index()].get_state_number();
    atn.get_expected_tokens(state, states_stack(ctx))
}

#[inline(never)]
fn rule_invocation_stack<'input, 'arena, TF>(
    parser: &(dyn Parser<'input, 'arena, TF> + '_),
) -> Vec<String>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
{
    let mut vec = Vec::new();
    let rule_names = parser.get_rule_names();
    let mut ctx: &dyn RuleContext<'arena> = parser.get_current_context().unwrap();
    loop {
        let rule_index = ctx.get_rule_index();
        vec.push(rule_names.get(rule_index).unwrap_or(&"n/a").to_string());
        ctx = if let Some(parent) = ctx.get_parent_ctx() {
            parent
        } else {
            break;
        }
    }
    vec
}

/// The error of a static table walk without an edge and without a fallback
/// alternative. The walk started at `start_index` and stopped at `cursor`.
#[cold]
#[inline(never)]
fn dfa_no_viable_alt<'input, 'arena, TF>(
    parser: &mut (dyn Parser<'input, 'arena, TF> + '_),
    atn_state: i32,
    start_index: isize,
    cursor: isize,
) -> ANTLRError
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
{
    let start = OwningToken::from(parser.get_input_stream().get(start_index) as &dyn Token);
    parser.get_input_stream_mut().seek(cursor);
    let offending = parser.get_input_stream_mut().lt(1);
    let error = match offending {
        Some(offending) => ANTLRError::no_alt_full(
            parser,
            atn_state,
            start,
            OwningToken::from(offending as &dyn Token),
        ),
        None => ANTLRError::no_alt(parser, atn_state),
    };
    parser.get_input_stream_mut().seek(start_index);
    error
}

/// Resolves a table walk that stopped at an escape or a conflict escape (see
/// [`BaseParser::dfa_terminal`]).
#[cold]
#[inline(never)]
fn dfa_escape<'input, 'arena, TF>(
    parser: &mut (dyn Parser<'input, 'arena, TF> + '_),
    table: &crate::dfa::static_parser_dfa::StaticParserTable,
    decision: i32,
    atn_state: i32,
    outcome: Option<crate::dfa::static_parser_dfa::Outcome>,
    start_index: isize,
) -> Result<i32, ANTLRError>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
{
    use crate::dfa::static_parser_dfa::Outcome;

    match outcome {
        Some(Outcome::Escape(Some(slot))) => parser.get_interpreter().resume_from_continuation(
            decision,
            atn_state,
            slot as usize,
            table.num_continuations(),
            table.continuation_at(slot),
            start_index,
            parser,
        ),
        Some(Outcome::Conflict(min_alt)) => {
            debug_assert_eq!(parser.get_input_stream().index(), start_index);
            parser
                .get_interpreter()
                .adaptive_predict_conflict(decision, atn_state, min_alt, parser)
        }
        _ => {
            debug_assert_eq!(parser.get_input_stream().index(), start_index);
            Ok(crate::atn::INVALID_ALT)
        }
    }
}

/// Consumes up to `count` tokens, but never the EOF token.
#[inline(never)]
fn skip_tokens<'input, 'arena, TF>(input: &mut dyn TokenStream<'input, 'arena, TF>, count: usize)
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
{
    for _ in 0..count {
        if input.la(1) != TOKEN_EOF {
            input.consume();
        }
    }
}

#[inline(never)]
fn dump_dfa<'input, 'arena, TF>(parser: &(dyn Parser<'input, 'arena, TF> + '_))
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
{
    let mut seen_one = false;
    for i in 0..parser.get_atn().decision_to_state.len() {
        let dfa = parser
            .get_interpreter()
            .decision_to_dfa(i)
            .expect("dfa should exist for each decision");
        if !dfa.is_empty() {
            if seen_one {
                println!()
            }
            println!("Decision {}:", dfa.decision);
            print!("{}", dfa.to_string(parser.get_vocabulary()));
            seen_one = true;
        }
    }
}

/// The parser state that the neutral parse of a shared-descent group saves and
/// restores (see [`BaseParser::begin_neutral_parse`]).
#[doc(hidden)]
#[derive(Debug)]
pub struct NeutralParse {
    start_index: isize,
    mark: isize,
    /// The stream index where the shared rule starts, after the prefix.
    shared_index: isize,
    children: usize,
    matched_eof: bool,
}

/// A shared rule parsed by a neutral parse, waiting for the re-descent to call
/// it (see [`BaseParser::resume_take`]).
struct Resume<'input, 'arena, Node, Tok>
where
    'input: 'arena,
    Node: NodeKindType<'arena, Tok>,
    Tok: Token + 'input,
{
    node: &'arena TreeNode<'input, 'arena, Node, Tok>,
    rule: usize,
    shared_index: isize,
    tail_index: isize,
    /// `matched_eof` after the shared rule.
    matched_eof: bool,
    mark: isize,
}

const INLINE_PRECEDENCE_CAP: usize = 16;

struct PrecedenceStack {
    top: i32,
    len: usize,
    inline: [i32; INLINE_PRECEDENCE_CAP],
    overflow: Vec<i32>,
}

impl PrecedenceStack {
    #[inline]
    fn new() -> Self {
        Self {
            top: 0,
            len: 1,
            inline: [0; INLINE_PRECEDENCE_CAP],
            overflow: Vec::new(),
        }
    }

    #[inline(always)]
    fn top(&self) -> i32 {
        self.top
    }

    #[inline(always)]
    fn push(&mut self, prec: i32) {
        let len = self.len;
        if len < INLINE_PRECEDENCE_CAP {
            self.inline[len] = prec;
        } else {
            self.push_overflow(prec);
        }
        self.len = len + 1;
        self.top = prec;
    }

    #[inline(always)]
    fn pop(&mut self) {
        let len = self.len;
        if len == 0 {
            return;
        }
        let new_len = len - 1;
        self.len = new_len;
        if new_len < INLINE_PRECEDENCE_CAP {
            self.top = if new_len == 0 {
                -1
            } else {
                self.inline[new_len - 1]
            };
        } else {
            self.top = self.pop_overflow(new_len);
        }
    }

    #[cold]
    #[inline(never)]
    fn push_overflow(&mut self, prec: i32) {
        self.overflow.push(prec);
    }

    #[cold]
    #[inline(never)]
    fn pop_overflow(&mut self, new_len: usize) -> i32 {
        self.overflow.pop();
        if new_len == INLINE_PRECEDENCE_CAP {
            self.inline[INLINE_PRECEDENCE_CAP - 1]
        } else {
            *self.overflow.last().unwrap()
        }
    }
}

fn guard_defers<'arena>(
    mut context: Option<&'arena dyn RuleContext<'arena>>,
    neutral_call_sites: &[(*const (), &'static [i32])],
    table: &crate::dfa::static_parser_dfa::StaticParserTable,
    group: u32,
) -> bool {
    while let Some(node) = context {
        let invoking_state = node.get_invoking_state();
        if invoking_state < 0 {
            return false;
        }
        let parent = node.get_parent_ctx();
        let parent_ptr = parent.map_or(std::ptr::null(), |parent| {
            (parent as *const dyn RuleContext<'arena>) as *const ()
        });
        if let Some((_, call_sites)) = neutral_call_sites
            .iter()
            .find(|&&(ptr, sites)| ptr == parent_ptr && sites.first() == Some(&invoking_state))
        {
            if call_sites
                .iter()
                .any(|&site| table.guard_step(group, site) == Some(true))
            {
                return true;
            }
            if call_sites
                .iter()
                .all(|&site| table.guard_step(group, site) == Some(false))
            {
                return false;
            }
            context = parent;
            continue;
        }
        match table.guard_step(group, invoking_state) {
            Some(true) => return true,
            Some(false) => return false,
            None => context = parent,
        }
    }
    false
}

/// Abstract base parser implementation
///
/// Only meant to be instantiated by generated parsers
pub struct BaseParser<'input, 'arena, Ext, Node, Input, TF>
where
    'input: 'arena,
    // Grammar-specific implementation of parser functionality required for
    // `ParserATNSimulator` to work
    Ext: ParserRecog<'input, 'arena, Self, TF::Tok> + 'arena,
    // Token factory used by the input stream
    TF: TokenFactory<'input, 'arena> + 'arena,
    // Token stream (lexer)
    Input: TokenStream<'input, 'arena, TF> + 'arena,
    Node: NodeKindType<'arena, TF::Tok>,
{
    interp: Option<ParserATNSimulator<'arena>>,
    atn_manager: &'static ParserATNSimulatorManager,
    global_cache_threshold: usize,

    /// Points to the current rule context node, or is null outside a rule.
    ///
    /// A non-null `ctx` always points to a rule context [`TreeNode`] in
    /// `arena`. Code mutates `ctx` only through `with_mut_ctx`,
    /// `with_mut_ctx_common`, or `add_child_to_ctx`. Code updates the `ctx`
    /// pointer only through `set_current_ctx`. Callers never dereference `ctx`
    /// directly. As a result, `ctx` and a `&mut TreeNode` parameter (for
    /// example, `localctx`) are never both `&mut` in the same stack frame.
    ctx: *mut (),

    /// true if parser reached EOF
    pub matched_eof: bool,

    /// Token stream that is currently used by this parser
    pub input: Input,
    precedence_stack: PrecedenceStack,

    parse_listeners: Vec<Box<Node::Listener>>,
    listeners_active: bool,
    _syntax_errors: Cell<i32>,
    error_listeners: ErrorListenerSet<'input, 'arena, TF>,
    /// Mutes the parse listeners while it is above zero. A counter, because
    /// the neutral parses of nested shared-descent groups nest (see
    /// [`Self::begin_neutral_parse`]).
    muted: u32,
    /// The pending re-descent of a shared-descent group (see
    /// [`Self::resume_neutral_parse`]).
    resume: Option<Resume<'input, 'arena, Node, TF::Tok>>,
    /// The `(parent_ctx_ptr, call_sites)` pairs of the active neutral parses,
    /// outermost first.
    neutral_call_sites: Vec<(*const (), &'static [i32])>,
    err_handler: ErrorStrategyDelegate<'input, 'arena, TF>,

    pub arena: &'arena Arena,
    ext: Ext,
    pd: PhantomData<(
        &'input (),
        &'arena TF,
        //        &'arena TreeNode<'input, 'arena, Node, TF::Tok>,
    )>,
}

struct ErrHandlerGuard<'p, 'input, 'arena, Ext, Node, Input, TF>
where
    'input: 'arena,
    Ext: ParserRecog<'input, 'arena, BaseParser<'input, 'arena, Ext, Node, Input, TF>, TF::Tok>
        + 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
    Node: NodeKindType<'arena, TF::Tok>,
{
    parser: &'p mut BaseParser<'input, 'arena, Ext, Node, Input, TF>,
    handler: Option<ErrorStrategyDelegate<'input, 'arena, TF>>,
}

impl<'p, 'input, 'arena, Ext, Node, Input, TF> Drop
    for ErrHandlerGuard<'p, 'input, 'arena, Ext, Node, Input, TF>
where
    'input: 'arena,
    Ext: ParserRecog<'input, 'arena, BaseParser<'input, 'arena, Ext, Node, Input, TF>, TF::Tok>
        + 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
    Node: NodeKindType<'arena, TF::Tok>,
{
    fn drop(&mut self) {
        if let Some(handler) = self.handler.take() {
            if self.parser.err_handler.is_taken() {
                self.parser.err_handler = handler;
            }
        }
    }
}

impl<'input, 'arena, Ext, Node, Input, TF> Debug
    for BaseParser<'input, 'arena, Ext, Node, Input, TF>
where
    'input: 'arena,
    Ext: ParserRecog<'input, 'arena, Self, TF::Tok> + 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
    Node: NodeKindType<'arena, TF::Tok>,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BaseParser")
            .field("matched_eof", &self.matched_eof)
            .finish_non_exhaustive()
    }
}

impl<'input, 'arena, Ext, Node, Input, TF> Deref
    for BaseParser<'input, 'arena, Ext, Node, Input, TF>
where
    'input: 'arena,
    Ext: ParserRecog<'input, 'arena, Self, TF::Tok> + 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
    Node: NodeKindType<'arena, TF::Tok>,
{
    type Target = Ext;

    fn deref(&self) -> &Self::Target {
        &self.ext
    }
}

impl<'input, 'arena, Ext, Node, Input, TF> DerefMut
    for BaseParser<'input, 'arena, Ext, Node, Input, TF>
where
    'input: 'arena,
    Ext: ParserRecog<'input, 'arena, Self, TF::Tok> + 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
    Node: NodeKindType<'arena, TF::Tok>,
{
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.ext
    }
}

pub trait ParserRecog<'input, 'arena, R, Tok>: Actions<'input, 'arena, R, Tok>
where
    'input: 'arena,
    R: RecognizerNode<'input, 'arena, Tok>,
    Tok: Token + 'input,
{
    fn get_atn_simulator_man(&self) -> &'static ParserATNSimulatorManager;
}

impl<'input, 'arena, Ext, Node, Input, TF> Recognizer<'input, 'arena, TF::Tok>
    for BaseParser<'input, 'arena, Ext, Node, Input, TF>
where
    'input: 'arena,
    Ext: ParserRecog<'input, 'arena, Self, TF::Tok> + 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
    Node: NodeKindType<'arena, TF::Tok>,
{
    fn sempred(&mut self, rule_index: i32, pred_index: i32, ctx_dependent: bool) -> bool {
        let localctx = if ctx_dependent { self.ctx() } else { None };
        Ext::sempred(localctx, rule_index, pred_index, self)
    }

    fn action(&mut self, rule_index: i32, action_index: i32) {
        let localctx = self.ctx();
        Ext::action(localctx, rule_index, action_index, self)
    }

    fn get_rule_names(&self) -> &[&str] {
        self.ext.get_rule_names()
    }

    fn get_vocabulary(&self) -> &dyn Vocabulary {
        self.ext.get_vocabulary()
    }

    fn get_grammar_file_name(&self) -> &str {
        self.ext.get_grammar_file_name()
    }

    fn get_atn(&self) -> &ATN {
        self.interp.as_ref().unwrap().atn()
    }
}

impl<'input, 'arena, Ext, Node, Input, TF> RecognizerNode<'input, 'arena, TF::Tok>
    for BaseParser<'input, 'arena, Ext, Node, Input, TF>
where
    'input: 'arena,
    Ext: ParserRecog<'input, 'arena, Self, TF::Tok> + 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
    Node: NodeKindType<'arena, TF::Tok>,
{
    type Node = Node;
}

impl<'input, 'arena, Ext, Node, Input, TF> Parser<'input, 'arena, TF>
    for BaseParser<'input, 'arena, Ext, Node, Input, TF>
where
    'input: 'arena,
    Ext: ParserRecog<'input, 'arena, Self, TF::Tok> + 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
    Node: NodeKindType<'arena, TF::Tok>,
{
    fn get_arena(&self) -> &'arena Arena {
        self.arena
    }

    #[inline(always)]
    fn get_interpreter(&self) -> &'arena ParserATNSimulator<'arena> {
        unsafe {
            std::mem::transmute::<&ParserATNSimulator<'arena>, &'arena ParserATNSimulator<'arena>>(
                self.interp.as_ref().unwrap(),
            )
        }
    }

    fn get_token_factory(&self) -> &TF {
        self.input.get_token_source().get_token_factory()
    }

    #[inline]
    fn get_current_context(
        &self,
    ) -> Option<&'arena dyn crate::parser_rule_context::ParserRuleContext<'input, 'arena>> {
        self.ctx().map(|ctx| ctx as _)
    }

    fn consume(
        &mut self,
        err_handler: &mut dyn ErrorStrategy<'input, 'arena, TF>,
    ) -> Result<(), ANTLRError> {
        self.consume_dyn(err_handler)
    }

    #[inline]
    fn sync(&mut self, state: i32) -> Result<bool, ANTLRError> {
        BaseParser::sync(self, state)
    }

    #[inline]
    fn precpred(&self, precedence: i32) -> bool {
        precedence >= self.get_precedence()
    }

    #[inline]
    fn get_input_stream_mut(&mut self) -> &mut dyn TokenStream<'input, 'arena, TF> {
        &mut self.input
    }

    #[inline]
    fn get_input_stream(&self) -> &dyn TokenStream<'input, 'arena, TF> {
        &self.input
    }

    #[inline(always)]
    fn get_current_token(&self) -> &'arena TF::Tok {
        self.input.current_token()
    }

    fn get_expected_tokens_at_rule_start<'a>(&'a self) -> Cow<'a, IntervalSet> {
        expected_tokens_at_rule_start(self)
    }

    fn get_expected_tokens<'a>(&'a self, state: i32) -> Cow<'a, IntervalSet> {
        expected_tokens(self, state)
    }

    fn add_error_listener(
        &mut self,
        listener: Box<
            dyn ErrorListener<'input, 'arena, DynParser<'input, 'arena, TF>, TF::Tok> + 'input,
        >,
    ) {
        self.error_listeners.add(listener);
    }

    fn remove_error_listeners(&mut self) {
        self.error_listeners.clear();
    }

    fn notify_error_listeners(
        &self,
        msg: String,
        offending_token: Option<isize>,
        err: Option<&ANTLRError>,
    ) {
        cell_update(&self._syntax_errors, |it| it + 1);
        self.error_listeners.notify(self, msg, offending_token, err);
    }

    fn report_attempting_full_context<'sim>(
        &self,
        dfa: &DFA<'sim, ATNConfigSet<'sim>>,
        start_index: isize,
        stop_index: isize,
        conflicting_alts: &BitSet,
        configs: &ATNConfigSet,
    ) {
        self.error_listeners.report_attempting_full_context(
            self,
            dfa,
            start_index,
            stop_index,
            conflicting_alts,
            configs,
        );
    }

    fn report_context_sensitivity<'sim>(
        &self,
        dfa: &DFA<'sim, ATNConfigSet<'sim>>,
        start_index: isize,
        stop_index: isize,
        prediction: i32,
        configs: &MutableATNConfigSet,
    ) {
        self.error_listeners.report_context_sensitivity(
            self,
            dfa,
            start_index,
            stop_index,
            prediction,
            configs,
        );
    }

    fn report_ambiguity<'sim>(
        &self,
        dfa: &DFA<'sim, ATNConfigSet<'sim>>,
        start_index: isize,
        stop_index: isize,
        exact: bool,
        ambig_alts: &BitSet,
        configs: &MutableATNConfigSet,
    ) {
        self.error_listeners.report_ambiguity(
            self,
            dfa,
            start_index,
            stop_index,
            exact,
            ambig_alts,
            configs,
        );
    }

    fn is_expected_token(&self, _symbol: i32) -> bool {
        unimplemented!()
    }

    #[inline(always)]
    fn get_precedence(&self) -> i32 {
        self.precedence_stack.top()
    }

    #[inline(always)]
    fn neutral_call_sites(&self) -> &[(*const (), &'static [i32])] {
        &self.neutral_call_sites
    }

    fn get_rule_invocation_stack(&self) -> Vec<String> {
        rule_invocation_stack(self)
    }

    // All conversions of `BaseParser` to `dyn Parser` are in this file. Thus
    // the code that the compiler makes for one parser type has one vtable.
    #[inline(never)]
    fn as_dyn_parser(&self) -> &(dyn Parser<'input, 'arena, TF> + '_) {
        self
    }

    #[inline(never)]
    fn as_dyn_parser_mut(&mut self) -> &mut (dyn Parser<'input, 'arena, TF> + '_) {
        self
    }
}

#[allow(missing_docs)] // todo docs
impl<'input, 'arena, Ext, Node, Input, TF> BaseParser<'input, 'arena, Ext, Node, Input, TF>
where
    'input: 'arena,
    Ext: ParserRecog<'input, 'arena, Self, TF::Tok> + 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
    Node: NodeKindType<'arena, TF::Tok>,
{
    /// Replaces the input token stream.
    ///
    /// It does not seek the old stream back to 0 or reset parser state. It is
    /// intended for a fresh stream before any rule invocation, so one parser
    /// (and its decision DFAs) can parse several inputs.
    pub fn set_input_stream(&mut self, input: Input) {
        self.input = input;
    }

    pub fn new_base_parser(arena: &'arena Arena, input: Input, ext: Ext) -> Self {
        Self::new_base_parser_with_delegate(arena, input, ext, ErrorStrategyDelegate::new_default())
    }

    pub fn new_base_parser_with_strategy(
        arena: &'arena Arena,
        input: Input,
        ext: Ext,
        strategy: Box<dyn ErrorStrategy<'input, 'arena, TF> + 'arena>,
    ) -> Self {
        Self::new_base_parser_with_delegate(arena, input, ext, unsafe {
            ErrorStrategyDelegate::new(strategy)
        })
    }

    pub(crate) fn new_base_parser_with_delegate(
        arena: &'arena Arena,
        input: Input,
        ext: Ext,
        err_handler: ErrorStrategyDelegate<'input, 'arena, TF>,
    ) -> Self {
        let atn_manager = ext.get_atn_simulator_man();
        let interp = ParserATNSimulator::new(atn_manager.get_simulator(arena));
        Self {
            atn_manager,
            interp: Some(interp),
            global_cache_threshold: 0,
            ctx: std::ptr::null_mut(),
            matched_eof: false,
            input,
            precedence_stack: PrecedenceStack::new(),
            parse_listeners: vec![],
            listeners_active: false,
            _syntax_errors: Cell::new(0),
            error_listeners: ErrorListenerSet::new(),
            muted: 0,
            resume: None,
            neutral_call_sites: Vec::new(),
            err_handler,
            arena,
            ext,
            pd: PhantomData,
        }
    }

    /// Replaces the error strategy of this parser.
    pub fn set_error_strategy(
        &mut self,
        strategy: Box<dyn ErrorStrategy<'input, 'arena, TF> + 'arena>,
    ) {
        self.err_handler = unsafe { ErrorStrategyDelegate::new(strategy) };
    }

    pub(crate) fn with_err_handler<R>(
        &mut self,
        f: impl FnOnce(&mut Self, &mut ErrorStrategyDelegate<'input, 'arena, TF>) -> R,
    ) -> R {
        let handler = std::mem::replace(&mut self.err_handler, ErrorStrategyDelegate::taken());
        let mut guard = ErrHandlerGuard {
            parser: self,
            handler: Some(handler),
        };
        let parser = &mut *guard.parser;
        let handler = guard.handler.as_mut().expect("error strategy is present");
        f(parser, handler)
    }

    pub fn set_global_cache_threshold(&mut self, threshold: usize) {
        self.global_cache_threshold = threshold;
    }

    pub fn get_interpreter_mut(&mut self) -> &mut ParserATNSimulator<'arena> {
        self.interp.as_mut().unwrap()
    }

    /// Returns true if `precedence` is at least the precedence of the current
    /// left-recursive rule.
    ///
    /// Generated parsers call this form. `_localctx` has no effect.
    #[inline]
    pub fn precpred(
        &self,
        _localctx: Option<&TreeNode<'input, 'arena, Node, TF::Tok>>,
        precedence: i32,
    ) -> bool {
        precedence >= self.get_precedence()
    }

    /// Predicts the alternative of a decision with its static SLL DFA table.
    ///
    /// Returns [`INVALID_ALT`] when the decision has no table and when the walk
    /// leaves the table at an escape state the generated code must handle with
    /// [`ParserATNSimulator::adaptive_predict`]. The virtual alternative of a
    /// shared-descent group is an escape too: this block has no arm for it (see
    /// [`Self::dfa_predict_virtual`]). A lookahead that has no table edge and no
    /// fallback alternative fails like the adaptive simulation does.
    ///
    /// The walk advances a lookahead cursor through [`TokenStream::next_lookahead`]
    /// without a stream position change or rewind.
    /// This keeps a k-token lookahead O(k) on a channel-filtering token stream.
    ///
    /// [`INVALID_ALT`]: crate::atn::INVALID_ALT
    #[inline]
    pub fn dfa_predict(&mut self, decision: i32, atn_state: i32) -> Result<i32, ANTLRError> {
        let alt = self.dfa_walk(decision, atn_state)?;
        if alt >= crate::dfa::static_parser_dfa::VIRTUAL_ALT_BASE {
            return Ok(crate::atn::INVALID_ALT);
        }
        Ok(alt)
    }

    /// Predicts like [`Self::dfa_predict`], but returns the virtual alternative
    /// of a shared-descent group (at or above
    /// [`VIRTUAL_ALT_BASE`](crate::dfa::static_parser_dfa::VIRTUAL_ALT_BASE))
    /// instead of deferring. A generated `DescentAltBlock` resolves the group to
    /// one of its member alternatives.
    #[inline]
    pub fn dfa_predict_virtual(
        &mut self,
        decision: i32,
        atn_state: i32,
    ) -> Result<i32, ANTLRError> {
        self.dfa_walk(decision, atn_state)
    }

    /// Predicts like [`Self::dfa_predict`], and syncs at `atn_state` when the
    /// prediction finds no viable alternative.
    ///
    /// Generated parsers use this form at decisions whose subrule cannot
    /// end the rule. After each sync that consumed tokens, the prediction
    /// starts again. The sync stays out of the inlined part of the walk.
    #[inline]
    pub fn dfa_predict_sync(&mut self, decision: i32, atn_state: i32) -> Result<i32, ANTLRError> {
        let alt = self.dfa_walk_sync(decision, atn_state)?;
        if alt >= crate::dfa::static_parser_dfa::VIRTUAL_ALT_BASE {
            return Ok(crate::atn::INVALID_ALT);
        }
        Ok(alt)
    }

    /// Predicts like [`Self::dfa_predict_virtual`], and syncs like
    /// [`Self::dfa_predict_sync`].
    #[inline]
    pub fn dfa_predict_virtual_sync(
        &mut self,
        decision: i32,
        atn_state: i32,
    ) -> Result<i32, ANTLRError> {
        self.dfa_walk_sync(decision, atn_state)
    }

    /// Predicts with [`ParserATNSimulator::adaptive_predict_sync`].
    #[inline]
    pub fn adaptive_predict_sync(
        &mut self,
        decision: i32,
        atn_state: i32,
    ) -> Result<i32, ANTLRError> {
        self.get_interpreter()
            .adaptive_predict_sync(decision, atn_state, self)
    }

    /// Synchronizes the input with the subrule decision or loop state `state`.
    #[cold]
    #[inline(never)]
    pub fn sync(&mut self, state: i32) -> Result<bool, ANTLRError> {
        self.with_err_handler(|parser, handler| {
            ErrorStrategy::sync(handler, parser.as_dyn_parser_mut(), state)
        })
    }

    /// Reports and recovers from a rule error, or returns unrecoverable errors.
    #[cold]
    #[inline(never)]
    pub fn handle_rule_error(&mut self, e: ANTLRError) -> Result<(), ANTLRError> {
        if !e.is_recoverable() {
            return Err(e);
        }
        self.with_err_handler(|parser, handler| {
            ErrorStrategy::report_error(handler, parser.as_dyn_parser_mut(), &e);
            ErrorStrategy::recover(handler, parser.as_dyn_parser_mut(), &e)
        })
    }

    /// Reports the error `e` to the error strategy.
    #[cold]
    #[inline(never)]
    pub fn report_error(&mut self, e: &ANTLRError) {
        self.with_err_handler(|parser, handler| {
            ErrorStrategy::report_error(handler, parser.as_dyn_parser_mut(), e);
        });
    }

    /// Recovers from the error `e` with the error strategy.
    #[cold]
    #[inline(never)]
    pub fn recover(&mut self, e: &ANTLRError) -> Result<(), ANTLRError> {
        self.with_err_handler(|parser, handler| {
            ErrorStrategy::recover(handler, parser.as_dyn_parser_mut(), e)
        })
    }

    /// Recovers from an inline match failure at `state`.
    #[inline]
    pub fn recover_inline(&mut self, state: i32) -> Result<&'arena TF::Tok, ANTLRError> {
        self.with_err_handler(|parser, handler| {
            ErrorStrategy::recover_inline(handler, parser.as_dyn_parser_mut(), state)
        })
    }

    /// Syncs at `atn_state` when an LL(1) block has no alternative for the
    /// current token.
    ///
    /// Returns `Ok(())` when the sync consumed tokens, and the block must
    /// match again. Otherwise returns the error of the sync, or a no viable
    /// alternative error at `atn_state`.
    #[cold]
    #[inline(never)]
    pub fn sync_or_no_alt(&mut self, atn_state: i32) -> Result<(), ANTLRError> {
        if self.sync(atn_state)? {
            Ok(())
        } else {
            Err(ANTLRError::no_alt(self, atn_state))
        }
    }

    /// The table walk of [`Self::dfa_predict`] and
    /// [`Self::dfa_predict_virtual`].
    ///
    /// An edge entry flags a target state where the walk stops, so the walk
    /// resolves an accept without consuming the token that leads into it. A
    /// one-token decision that accepts returns before it marks the input.
    #[inline]
    fn dfa_walk(&mut self, decision: i32, atn_state: i32) -> Result<i32, ANTLRError> {
        self.dfa_walk_with(decision, |parser, table, token, entry| {
            parser.dfa_walk_steps(table, decision, atn_state, token, entry)
        })
    }

    /// The table walk of [`Self::dfa_predict_sync`] and
    /// [`Self::dfa_predict_virtual_sync`].
    #[inline]
    fn dfa_walk_sync(&mut self, decision: i32, atn_state: i32) -> Result<i32, ANTLRError> {
        self.dfa_walk_with(decision, |parser, table, token, entry| {
            parser.dfa_walk_steps_sync(table, decision, atn_state, token, entry)
        })
    }

    /// The start of a table walk: the walk resolves a one-token decision
    /// that accepts, and continues every other walk with `steps`.
    #[inline(always)]
    fn dfa_walk_with(
        &mut self,
        decision: i32,
        steps: impl FnOnce(
            &mut Self,
            &'static crate::dfa::static_parser_dfa::StaticParserTable,
            i32,
            u16,
        ) -> Result<i32, ANTLRError>,
    ) -> Result<i32, ANTLRError> {
        use crate::dfa::static_parser_dfa::{NO_EDGE, STATE_MASK, TERMINAL_BIT};

        let Some(tables) = self.get_interpreter().static_parser_tables() else {
            return Ok(crate::atn::INVALID_ALT);
        };
        let Some(table) = tables.table(decision, self.get_precedence()) else {
            return Ok(crate::atn::INVALID_ALT);
        };
        let token = self.input.la(1);
        let entry = table.start_entry(token);
        if entry >= TERMINAL_BIT && entry != NO_EDGE {
            // SAFETY: every edge target of the image is a state.
            let outcome = unsafe { table.outcome_unchecked(usize::from(entry & STATE_MASK)) };
            if outcome > 0 {
                return Ok(outcome);
            }
        }
        steps(self, table, token, entry)
    }

    /// Continues [`Self::dfa_walk_steps`], and syncs at `atn_state` when the
    /// walk finds no viable alternative. After each sync that consumed
    /// tokens, the walk starts again.
    #[inline(never)]
    fn dfa_walk_steps_sync(
        &mut self,
        table: &crate::dfa::static_parser_dfa::StaticParserTable,
        decision: i32,
        atn_state: i32,
        token: i32,
        entry: u16,
    ) -> Result<i32, ANTLRError> {
        self.dfa_walk_steps(table, decision, atn_state, token, entry)
            .or_else(|error| {
                crate::error_strategy::sync_and_predict_again(self, atn_state, error, |parser| {
                    parser.dfa_walk(decision, atn_state)
                })
            })
    }

    /// Continues [`Self::dfa_walk`] from the start state, whose entry for
    /// `token` is `entry`.
    fn dfa_walk_steps(
        &mut self,
        table: &crate::dfa::static_parser_dfa::StaticParserTable,
        decision: i32,
        atn_state: i32,
        mut token: i32,
        mut entry: u16,
    ) -> Result<i32, ANTLRError> {
        use crate::dfa::static_parser_dfa::{Outcome, NO_EDGE, STATE_MASK, TERMINAL_BIT};

        let start_index = self.input.index();
        let mark = self.input.mark();
        let mut cursor = start_index;
        let mut state = 0_usize;
        let result = loop {
            if entry == NO_EDGE {
                break self.dfa_no_edge(table, decision, atn_state, state, start_index, cursor);
            }
            let target = usize::from(entry & STATE_MASK);
            if entry & TERMINAL_BIT != 0 {
                // SAFETY: every edge target of the image is a state.
                let outcome = unsafe { table.outcome_unchecked(target) };
                if outcome > 0 {
                    break Ok(outcome);
                }
                let outcome = Outcome::decode(outcome);
                if matches!(outcome, Some(Outcome::Escape(Some(_)))) {
                    self.input.seek(cursor);
                    if token != TOKEN_EOF {
                        // A frontier continuation resumes after the token that
                        // led into the escape state.
                        self.input.consume();
                    }
                }
                break self.dfa_terminal(table, decision, atn_state, outcome, start_index);
            }
            if token != TOKEN_EOF {
                (cursor, token) = self.input.next_lookahead(cursor);
            }
            state = target;
            // SAFETY: `state` is the target of an edge without
            // `TERMINAL_BIT`, so it is a walked state.
            entry = unsafe { table.edge_entry_unchecked(state, token) };
        };
        self.input.release(mark);
        result
    }

    /// Resolves a table walk without an edge for the current token: the start
    /// state may stop the walk itself, and otherwise the state falls back to
    /// an alternative that already left the decision or fails.
    #[cold]
    fn dfa_no_edge(
        &mut self,
        table: &crate::dfa::static_parser_dfa::StaticParserTable,
        decision: i32,
        atn_state: i32,
        state: usize,
        start_index: isize,
        cursor: isize,
    ) -> Result<i32, ANTLRError> {
        use crate::dfa::static_parser_dfa::Outcome;

        // SAFETY: `state` is 0 or an edge target.
        let outcome = unsafe { table.outcome_unchecked(state) };
        if outcome > 0 {
            return Ok(outcome);
        }
        if outcome != 0 {
            return self.dfa_terminal(
                table,
                decision,
                atn_state,
                Outcome::decode(outcome),
                start_index,
            );
        }
        if let Some(fallback) = table.fallback(state as i32) {
            return Ok(fallback);
        }
        Err(dfa_no_viable_alt(self, atn_state, start_index, cursor))
    }

    /// Resolves a table walk that stopped at an escape, conflict escape, or
    /// guarded state. A frontier continuation resumes from the current
    /// position. Every other outcome expects the stream at `start_index`.
    #[cold]
    fn dfa_terminal(
        &mut self,
        table: &crate::dfa::static_parser_dfa::StaticParserTable,
        decision: i32,
        atn_state: i32,
        outcome: Option<crate::dfa::static_parser_dfa::Outcome>,
        start_index: isize,
    ) -> Result<i32, ANTLRError> {
        use crate::dfa::static_parser_dfa::Outcome;

        match outcome {
            Some(Outcome::Guarded(guard)) => {
                debug_assert_eq!(self.input.index(), start_index);
                let defers = self.guard_defers(table, guard.group);
                Ok(if defers { guard.defer_alt } else { guard.alt })
            }
            _ => dfa_escape(self, table, decision, atn_state, outcome, start_index),
        }
    }

    /// Whether the stack guard of a guarded state defers.
    ///
    /// A guarded conflict (an optional-postfix take or a precedence loop's
    /// iterate) resolves to the guarded alternative unless the real parse
    /// stack's epsilon-pop chase can reach a guard root of the state's guard
    /// group. The walk stops at the first invoking state whose follow region
    /// cannot reach its own rule's stop.
    fn guard_defers(
        &self,
        table: &crate::dfa::static_parser_dfa::StaticParserTable,
        group: u32,
    ) -> bool {
        guard_defers(
            self.ctx()
                .map(|node| node as &'arena dyn RuleContext<'arena>),
            &self.neutral_call_sites,
            table,
            group,
        )
    }
    /// Whether a shared-descent group can start a neutral parse here.
    /// A group cannot start while the re-descent of another group is pending.
    ///
    /// A group also cannot start in the SLL prediction mode. For an ambiguous
    /// input, SLL resolves the conflict of the decision to its minimum
    /// alternative, but the tail dispatch after the shared rule can select
    /// another member.
    #[doc(hidden)]
    pub fn descent_ready(&mut self) -> bool {
        self.drop_stale_resume();
        self.resume.is_none() && self.get_interpreter().get_prediction_mode() != PredictionMode::SLL
    }

    /// Ends a re-descent that moved past the start of its shared rule without
    /// calling it. An error recovery in the prefix can do that; the kept
    /// subtree is then useless.
    fn drop_stale_resume(&mut self) {
        let index = self.input.index();
        if let Some(resume) = self.resume.take_if(|resume| index > resume.shared_index) {
            self.input.release(resume.mark);
        }
    }

    /// Starts the neutral parse of a shared-descent group: the generated block
    /// calls the shared rule once, with parse listeners muted, to read the
    /// token after it.
    ///
    /// Skips the `prefix_len` leading tokens of the group (the table walk read
    /// them) and records the group `call_sites` so full-context prediction
    /// inside the shared rule sees the follow state of every member. Finish with
    /// [`Self::resume_neutral_parse`] to keep its subtree for the re-descent,
    /// or [`Self::abort_neutral_parse`] when the shared rule exits with an
    /// unrecoverable error.
    #[doc(hidden)]
    pub fn begin_neutral_parse(
        &mut self,
        call_sites: &'static [i32],
        prefix_len: usize,
    ) -> NeutralParse {
        let ctx = self.ctx();
        let start_index = self.input.index();
        let mark = self.input.mark();
        // Skip by consuming, not by index arithmetic: a channel-filtering
        // stream has off-channel tokens between the prefix tokens.
        skip_tokens(&mut self.input, prefix_len);
        let neutral = NeutralParse {
            start_index,
            mark,
            shared_index: self.input.index(),
            children: ctx.map_or(0, |ctx| ctx.get_child_count()),
            matched_eof: self.matched_eof,
        };
        self.neutral_call_sites.push((self.ctx, call_sites));
        self.muted += 1;
        self.update_listeners_active();
        neutral
    }

    /// Releases a neutral parse when the shared rule returned an
    /// unrecoverable error.
    #[doc(hidden)]
    pub fn abort_neutral_parse(&mut self, neutral: NeutralParse) {
        debug_assert!(self.muted > 0, "no neutral parse is active");
        self.muted -= 1;
        self.update_listeners_active();
        self.neutral_call_sites.pop();
        self.input.release(neutral.mark);
    }

    /// Finishes a neutral parse and keeps the subtree `node` of the shared rule
    /// `rule` for the re-descent.
    ///
    /// Rewinds the stream to the decision start and detaches `node` from the
    /// current context so the member alternative can re-descend through its
    /// prefix to its call of the shared rule, where [`Self::resume_take`]
    /// grafts `node` back and seeks to the tail.
    #[doc(hidden)]
    pub fn resume_neutral_parse(
        &mut self,
        neutral: NeutralParse,
        node: &'arena TreeNode<'input, 'arena, Node, TF::Tok>,
        rule: usize,
    ) {
        debug_assert!(self.muted > 0, "no neutral parse is active");
        self.muted -= 1;
        self.update_listeners_active();
        self.neutral_call_sites.pop();
        // The mark stays until the re-descent seeks forward to the tail.
        self.resume = Some(Resume {
            node,
            rule,
            shared_index: neutral.shared_index,
            tail_index: self.input.index(),
            matched_eof: self.matched_eof,
            mark: neutral.mark,
        });
        self.input.seek(neutral.start_index);
        if let Some(ctx) = unsafe { self.ctx_mut() } {
            ctx.truncate_children(neutral.children);
        }
        self.matched_eof = neutral.matched_eof;
    }

    /// Returns the subtree that a neutral parse kept for the shared rule
    /// `rule`, when the re-descent calls it at the position where the neutral
    /// parse started it. The subtree is grafted under the current context, the
    /// muted listener events are replayed, and the stream moves to the token
    /// after the subtree.
    ///
    /// Returns `None` when no re-descent is pending or `rule` is another rule.
    /// A call of `rule` at another position ends the re-descent: the kept
    /// subtree does not belong there, so the rule parses normally.
    #[doc(hidden)]
    #[inline(always)]
    pub fn resume_take(
        &mut self,
        rule: usize,
        invoking_state: i32,
    ) -> Result<Option<&'arena TreeNode<'input, 'arena, Node, TF::Tok>>, ANTLRError> {
        let Some(resume) = self.resume.take_if(|resume| resume.rule == rule) else {
            return Ok(None);
        };

        self.resume_take_cold(resume, invoking_state)
    }

    #[cold]
    #[inline(never)]
    fn resume_take_cold(
        &mut self,
        resume: Resume<'input, 'arena, Node, TF::Tok>,
        invoking_state: i32,
    ) -> Result<Option<&'arena TreeNode<'input, 'arena, Node, TF::Tok>>, ANTLRError> {
        if self.input.index() != resume.shared_index {
            self.input.release(resume.mark);
            return Ok(None);
        }

        let node = resume.node;
        let parent = self.ctx();
        self.add_child_to_ctx(node);
        // The neutral parse created the context under the decision's context
        // at the time; the re-descent's context and call site may differ.
        self.set_current_ctx(Some(node));
        self.with_mut_ctx(|ctx| {
            ctx.set_parent(parent);
            ctx.set_invoking_state(invoking_state);
        });
        self.set_current_ctx(parent);
        if self.listeners_active {
            self.replay_listener_events(node)?;
        }
        self.matched_eof = resume.matched_eof;
        self.input.seek(resume.tail_index);
        self.input.release(resume.mark);
        Ok(Some(node))
    }

    /// Fires the parse listener events of the subtree `root` in the order of
    /// a live parse: enter events in listener order, exit events in reverse
    /// listener order.
    ///
    /// A live parse of a left-recursive rule exits the previous context of
    /// the operator loop before it enters the new recursion context, and that
    /// previous context is the first child of the new one. So the replay
    /// visits such a first child before it enters its parent.
    fn replay_listener_events(
        &mut self,
        root: &'arena TreeNode<'input, 'arena, Node, TF::Tok>,
    ) -> Result<(), ANTLRError> {
        struct Frame<'a, T> {
            node: &'a T,
            next_child: usize,
            entered: bool,
        }
        // An explicit stack: the subtree can be as deep as the input.
        let mut stack = vec![Frame {
            node: root,
            next_child: 0,
            entered: false,
        }];
        while let Some(Frame {
            node,
            mut next_child,
            mut entered,
        }) = stack.pop()
        {
            if let Some(terminal) = node.as_terminal_node() {
                for listener in &mut self.parse_listeners {
                    listener.visit_terminal(terminal)?;
                }
                continue;
            }
            if let Some(error) = node.as_error_node() {
                for listener in &mut self.parse_listeners {
                    listener.visit_error_node(error)?;
                }
                continue;
            }
            if !entered {
                let previous = if next_child == 0 {
                    self.recursion_predecessor(node)
                } else {
                    None
                };
                if let Some(previous) = previous {
                    stack.push(Frame {
                        node,
                        next_child: 1,
                        entered: false,
                    });
                    stack.push(Frame {
                        node: previous,
                        next_child: 0,
                        entered: false,
                    });
                    continue;
                }
                for listener in self.parse_listeners.iter_mut() {
                    listener.enter_every_rule(node)?;
                    node.enter_rule(listener)?;
                }
                entered = true;
            }
            if let Some(child) = node.get_child(next_child) {
                next_child += 1;
                stack.push(Frame {
                    node,
                    next_child,
                    entered,
                });
                stack.push(Frame {
                    node: child,
                    next_child: 0,
                    entered: false,
                });
            } else {
                for listener in self.parse_listeners.iter_mut().rev() {
                    node.exit_rule(listener)?;
                    listener.exit_every_rule(node)?;
                }
            }
        }
        Ok(())
    }

    /// The previous context of the left-recursive operator loop that created
    /// the recursion context `node`: its first child, a context of the same
    /// rule that `push_new_recursion_context` re-parented with the rule start
    /// state as its invoking state.
    fn recursion_predecessor(
        &self,
        node: &'arena TreeNode<'input, 'arena, Node, TF::Tok>,
    ) -> Option<&'arena TreeNode<'input, 'arena, Node, TF::Tok>> {
        let first = node.get_child(0)?;
        if first.as_terminal_node().is_some() || first.as_error_node().is_some() {
            return None;
        }
        let rule = node.get_rule_index();
        let start = self.get_interpreter().atn().rule_to_start_state.get(rule)?;
        (first.get_rule_index() == rule && first.get_invoking_state() == start.get_state_number())
            .then_some(first)
    }

    /// If current context is same as the given one by pointer comparison
    #[inline]
    pub fn ctx_is(&self, other: Option<&'arena TreeNode<'input, 'arena, Node, TF::Tok>>) -> bool {
        if self.ctx.is_null() && other.is_none() {
            true
        } else if self.ctx.is_null() || other.is_none() {
            false
        } else {
            std::ptr::eq(self.ctx, other.unwrap() as *const _ as *const ())
        }
    }

    /// Gets a reference to current context.
    #[inline]
    pub fn ctx(&self) -> Option<&'arena TreeNode<'input, 'arena, Node, TF::Tok>> {
        if self.ctx.is_null() {
            None
        } else {
            unsafe { Some(&*(self.ctx as *const TreeNode<'input, 'arena, Node, TF::Tok>)) }
        }
    }

    /// Gets a mutable reference to current context.
    ///
    /// # Safety
    /// Follows the same safety rules as dereferencing *mut to &mut
    #[inline]
    pub unsafe fn ctx_mut(
        &mut self,
    ) -> Option<&'arena mut TreeNode<'input, 'arena, Node, TF::Tok>> {
        if self.ctx.is_null() {
            None
        } else {
            Some(&mut *(self.ctx as *mut TreeNode<'input, 'arena, Node, TF::Tok>))
        }
    }

    #[inline(always)]
    fn ctx_common(&self) -> Option<&'arena ParserRuleContextCommon<'input, 'arena, Node, TF::Tok>> {
        self.ctx().map(|node| {
            // SAFETY: `self.ctx` always points to a rule context node in `self.arena`.
            unsafe { ParserRuleContextCommon::cast_from_unchecked(node) }
        })
    }

    #[inline]
    fn parent_ctx(&self) -> Option<&'arena TreeNode<'input, 'arena, Node, TF::Tok>> {
        self.ctx_common().and_then(|ctx| ctx.parent)
    }

    #[inline(always)]
    fn set_current_ctx(&mut self, ctx: Option<&'arena TreeNode<'input, 'arena, Node, TF::Tok>>) {
        self.ctx = match ctx {
            Some(ctx) => {
                debug_assert!(ctx.node_tag().is_context());
                ctx as *const TreeNode<'input, 'arena, Node, TF::Tok> as *mut ()
            }
            None => std::ptr::null_mut(),
        };
    }

    #[inline(always)]
    fn update_listeners_active(&mut self) {
        self.listeners_active = self.muted == 0 && !self.parse_listeners.is_empty();
    }

    #[inline(always)]
    fn add_child_to_ctx(&mut self, child: &'arena TreeNode<'input, 'arena, Node, TF::Tok>) {
        if !self.ctx.is_null() {
            let arena = self.arena;
            self.with_mut_ctx_common(|common| common.children.push(child, arena));
        }
    }

    #[inline(always)]
    pub fn with_mut_ctx<F, R>(&mut self, f: F) -> R
    where
        F: FnOnce(&mut TreeNode<'input, 'arena, Node, TF::Tok>) -> R,
    {
        debug_assert!(!self.ctx.is_null());
        unsafe { f(&mut *(self.ctx as *mut TreeNode<'input, 'arena, Node, TF::Tok>)) }
    }

    #[inline(always)]
    fn with_mut_ctx_common<F, R>(&mut self, f: F) -> R
    where
        F: FnOnce(&mut ParserRuleContextCommon<'input, 'arena, Node, TF::Tok>) -> R,
    {
        self.with_mut_ctx(|ctx| {
            // SAFETY: `self.ctx` always points to a rule context node in `self.arena`.
            f(unsafe { ctx.as_rule_context_common_mut_unchecked() })
        })
    }

    #[cold]
    #[inline(never)]
    fn visit_terminal_listeners(
        &mut self,
        node: &'arena TreeNode<'input, 'arena, Node, TF::Tok>,
    ) -> Result<(), ANTLRError> {
        let terminal = node
            .as_terminal_node()
            .expect("node was created as terminal node");
        for listener in &mut self.parse_listeners {
            listener.visit_terminal(terminal)?;
        }
        Ok(())
    }

    #[cold]
    #[inline(never)]
    fn consume_error_node(&mut self, o: &'arena TF::Tok) -> Result<(), ANTLRError> {
        let node = self.create_error_node(o)?;
        self.add_child_to_ctx(node);
        if self.listeners_active {
            let error = node
                .as_error_node()
                .expect("node was created as error node");
            for listener in &mut self.parse_listeners {
                listener.visit_error_node(error)?;
            }
        }
        Ok(())
    }

    #[inline(always)]
    fn in_error_recovery_mode(&mut self) -> bool {
        match self.err_handler.in_error_recovery_mode_fast() {
            Some(mode) => mode,
            None => self.in_error_recovery_mode_custom(),
        }
    }

    #[cold]
    #[inline(never)]
    fn in_error_recovery_mode_custom(&mut self) -> bool {
        self.with_err_handler(|parser, handler| {
            ErrorStrategy::in_error_recovery_mode(handler, parser.as_dyn_parser_mut())
        })
    }

    #[inline(always)]
    pub fn report_match(&mut self) {
        if !self.err_handler.report_match_fast() {
            self.report_match_custom();
        }
    }

    #[cold]
    #[inline(never)]
    fn report_match_custom(&mut self) {
        self.with_err_handler(|parser, handler| {
            ErrorStrategy::report_match(handler, parser.as_dyn_parser_mut());
        });
    }

    #[inline]
    fn consume_current(&mut self, o: &'arena TF::Tok, is_eof: bool) -> Result<(), ANTLRError> {
        if !is_eof {
            self.input.consume();
        }
        if self.in_error_recovery_mode() {
            return self.consume_error_node(o);
        }
        self.add_token_node(o)
    }

    /// Consumes the current token like [`Self::consume`], for an error
    /// strategy that is a `dyn ErrorStrategy`.
    #[inline(never)]
    fn consume_dyn(
        &mut self,
        err_handler: &mut dyn ErrorStrategy<'input, 'arena, TF>,
    ) -> Result<(), ANTLRError> {
        let o = self.get_current_token();
        if self.input.la(1) != TOKEN_EOF {
            self.input.consume();
        }
        if err_handler.in_error_recovery_mode(self) {
            return self.consume_error_node(o);
        }
        self.add_token_node(o)
    }

    #[inline(always)]
    fn add_token_node(&mut self, o: &'arena TF::Tok) -> Result<(), ANTLRError> {
        let node = self.create_token_node(o)?;
        self.add_child_to_ctx(node);
        if self.listeners_active {
            self.visit_terminal_listeners(node)?;
        }
        Ok(())
    }

    #[cold]
    #[inline(never)]
    fn match_recover_inline(&mut self, state: i32) -> Result<&'arena TF::Tok, ANTLRError> {
        let token = self.recover_inline(state)?;
        if token.get_token_index() == -1 {
            let err_node = self.create_error_node(token)?;
            self.add_child_to_ctx(err_node);
        }
        Ok(token)
    }

    /// Consumes the current token, and adds it to the current rule context.
    ///
    /// Generated parsers call this form.
    #[inline]
    pub fn consume(&mut self) -> Result<(), ANTLRError> {
        let o = self.get_current_token();
        let is_eof = self.input.la(1) == TOKEN_EOF;
        self.consume_current(o, is_eof)
    }

    #[inline]
    pub fn match_token(&mut self, ttype: i32, state: i32) -> Result<&'arena TF::Tok, ANTLRError> {
        if self.input.la(1) == ttype {
            let token = self.get_current_token();
            let is_eof = ttype == TOKEN_EOF;
            if is_eof {
                self.matched_eof = true;
            }
            self.report_match();
            self.consume_current(token, is_eof)?;
            Ok(token)
        } else {
            self.match_recover_inline(state)
        }
    }

    #[inline]
    pub fn match_wildcard(&mut self, state: i32) -> Result<&'arena TF::Tok, ANTLRError> {
        if self.input.la(1) > 0 {
            let token = self.get_current_token();
            self.report_match();
            self.consume_current(token, false)?;
            Ok(token)
        } else {
            self.match_recover_inline(state)
        }
    }

    /// Adds parse listener for this parser
    /// returns `listener_id` that can be used later to get listener back
    ///
    /// ### Example for listener usage:
    /// todo
    pub fn add_dyn_parse_listener(&mut self, listener: Box<Node::Listener>) {
        self.parse_listeners.push(listener);
        self.update_listeners_active();
    }

    /// Removes parse listener with corresponding `listener_id`, casts it back to user type and returns it to the caller.
    /// `listener_id` is returned when listener is added via `add_parse_listener`
    pub fn remove_parse_listener<L>(&mut self, listener_id: ListenerId<L>) -> Box<L>
    where
        L: ParseTreeListener<'arena, Node, TF::Tok>,
    {
        let index = self
            .parse_listeners
            .iter()
            .position(|it| ListenerId::new(it).actual_id == listener_id.actual_id)
            .expect("listener not found");
        let removed = self.parse_listeners.remove(index);
        self.update_listeners_active();
        unsafe { listener_id.into_listener(removed) }
    }

    /// Removes all added parse listeners without returning them
    pub fn remove_parse_listeners(&mut self) {
        self.parse_listeners.clear();
        self.update_listeners_active();
    }

    #[inline]
    pub fn trigger_enter_rule_event(&mut self) -> Result<(), ANTLRError> {
        if !self.listeners_active {
            return Ok(());
        }
        self.trigger_enter_rule_event_cold()
    }

    #[cold]
    #[inline(never)]
    fn trigger_enter_rule_event_cold(&mut self) -> Result<(), ANTLRError> {
        let ctx = self.ctx().unwrap();
        for listener in self.parse_listeners.iter_mut() {
            listener.enter_every_rule(ctx)?;
            ctx.enter_rule(listener)?;
        }
        Ok(())
    }

    #[inline]
    pub fn trigger_exit_rule_event(&mut self) -> Result<(), ANTLRError> {
        if !self.listeners_active {
            return Ok(());
        }
        self.trigger_exit_rule_event_cold()
    }

    #[cold]
    #[inline(never)]
    fn trigger_exit_rule_event_cold(&mut self) -> Result<(), ANTLRError> {
        let ctx = self.ctx().unwrap();
        for listener in self.parse_listeners.iter_mut().rev() {
            ctx.exit_rule(listener)?;
            listener.exit_every_rule(ctx)?;
        }
        Ok(())
    }

    #[inline]
    pub fn enter_rule(
        &mut self,
        localctx: &'arena mut TreeNode<'input, 'arena, Node, TF::Tok>,
    ) -> Result<(), ANTLRError> {
        debug_assert!(localctx.node_tag().is_context());

        let start = self.input.lt(1);
        let parent = {
            // SAFETY: `localctx` is a rule context node allocated in `self.arena`.
            let common = unsafe { localctx.as_rule_context_common_mut_unchecked() };
            common.start = start;
            common.parent
        };
        let child: &'arena TreeNode<'input, 'arena, Node, TF::Tok> = localctx;

        self.set_current_ctx(parent);
        self.add_child_to_ctx(child);
        self.set_current_ctx(Some(child));

        if self.listeners_active {
            self.trigger_enter_rule_event_cold()?;
        }

        Ok(())
    }

    #[inline]
    pub fn exit_rule(
        &mut self,
    ) -> Result<&'arena TreeNode<'input, 'arena, Node, TF::Tok>, ANTLRError> {
        debug_assert!(self.ctx().is_some());

        let stop = if self.matched_eof {
            // if we have matched EOF, it cannot consume past EOF so we use LT(1) here
            self.input.lt(1)
        } else {
            // stop node is what we just matched
            self.input.lt(-1)
        };
        self.with_mut_ctx_common(|common| common.stop = stop);
        if self.listeners_active {
            self.trigger_exit_rule_event_cold()?;
        }

        let ctx = unsafe { self.ctx_common().unwrap_unchecked() };
        let child = ctx.as_node();
        self.set_current_ctx(ctx.parent);

        Ok(child)
    }

    #[inline]
    pub fn enter_recursion_rule(
        &mut self,
        localctx: &'arena mut TreeNode<'input, 'arena, Node, TF::Tok>,
        precedence: i32,
    ) -> Result<(), ANTLRError> {
        debug_assert!(localctx.node_tag().is_context());

        self.precedence_stack.push(precedence);
        self.set_current_ctx(Some(localctx));
        let start = self.input.lt(1);
        self.with_mut_ctx_common(|ctx| ctx.start = start);
        if self.listeners_active {
            self.trigger_enter_rule_event_cold()?;
        }

        Ok(())
    }

    #[inline]
    pub fn push_new_recursion_context(
        &mut self,
        localctx: &'arena mut TreeNode<'input, 'arena, Node, TF::Tok>,
        state: i32,
    ) -> Result<&'arena TreeNode<'input, 'arena, Node, TF::Tok>, ANTLRError> {
        debug_assert!(self.ctx().is_some());
        debug_assert!(localctx.node_tag().is_context());

        let stop = self.input.lt(-1);
        let next: &'arena TreeNode<'input, 'arena, Node, TF::Tok> = localctx;
        let start = self.with_mut_ctx_common(|prev| {
            prev.as_node_mut().set_invoking_state(state);
            prev.parent = Some(next);
            prev.stop = stop;
            prev.start
        });
        let prev = unsafe { self.ctx().unwrap_unchecked() };
        self.set_current_ctx(Some(next));
        let arena = self.arena;
        self.with_mut_ctx_common(|next_ctx| {
            next_ctx.start = start;
            next_ctx.children.push(prev, arena);
        });
        if self.listeners_active {
            self.trigger_enter_rule_event_cold()?;
        }
        Ok(prev)
    }

    #[cold]
    #[inline(never)]
    fn unroll_recursion_exit_events_cold(
        &mut self,
        parent_ctx: Option<&'arena TreeNode<'input, 'arena, Node, TF::Tok>>,
    ) -> Result<(), ANTLRError> {
        debug_assert!(self.ctx().is_some());

        while !self.ctx_is(parent_ctx) {
            self.trigger_exit_rule_event_cold()?;
            self.set_current_ctx(self.parent_ctx());
        }
        Ok(())
    }

    #[inline]
    pub fn unroll_recursion_context(
        &mut self,
        parent_ctx: Option<&'arena TreeNode<'input, 'arena, Node, TF::Tok>>,
    ) -> Result<&'arena TreeNode<'input, 'arena, Node, TF::Tok>, ANTLRError> {
        debug_assert!(self.ctx().is_some());

        self.precedence_stack.pop();
        let stop = self.input.lt(-1);
        if self.listeners_active {
            self.with_mut_ctx_common(|common| common.stop = stop);
            let retctx = unsafe { self.ctx().unwrap_unchecked() };
            self.unroll_recursion_exit_events_cold(parent_ctx)?;
            self.set_current_ctx(Some(retctx));
            self.with_mut_ctx_common(|common| common.parent = parent_ctx);
            self.set_current_ctx(parent_ctx);
            self.add_child_to_ctx(retctx);
            Ok(retctx)
        } else {
            self.with_mut_ctx_common(|common| {
                common.stop = stop;
                common.parent = parent_ctx;
            });
            let retctx = unsafe { self.ctx().unwrap_unchecked() };
            self.set_current_ctx(parent_ctx);
            self.add_child_to_ctx(retctx);
            Ok(retctx)
        }
    }

    #[inline]
    #[allow(clippy::mut_from_ref)] // &mut is from the arena allocation
    fn create_token_node(
        &self,
        token: &'arena TF::Tok,
    ) -> Result<&'arena mut TreeNode<'input, 'arena, Node, TF::Tok>, ANTLRError> {
        let ptr = TreeNode::create_token_node(self.arena, token);
        if ptr.is_null() {
            #[cfg(feature = "arena-allocation-limit")]
            {
                Err(ANTLRError::arena_allocation_limit_exceeded(
                    self.arena.allocation_limit_bytes(),
                    self.arena.used_bytes(),
                ))
            }
            #[cfg(not(feature = "arena-allocation-limit"))]
            {
                std::alloc::handle_alloc_error(std::alloc::Layout::new::<
                    TreeNode<'input, 'arena, Node, TF::Tok>,
                >())
            }
        } else {
            Ok(unsafe { &mut *ptr })
        }
    }

    #[allow(clippy::mut_from_ref)] // &mut is from the arena allocation
    fn create_error_node(
        &self,
        token: &'arena TF::Tok,
    ) -> Result<&'arena mut TreeNode<'input, 'arena, Node, TF::Tok>, ANTLRError> {
        let ptr = TreeNode::create_error_node(self.arena, token);
        if ptr.is_null() {
            #[cfg(feature = "arena-allocation-limit")]
            {
                Err(ANTLRError::arena_allocation_limit_exceeded(
                    self.arena.allocation_limit_bytes(),
                    self.arena.used_bytes(),
                ))
            }
            #[cfg(not(feature = "arena-allocation-limit"))]
            {
                std::alloc::handle_alloc_error(std::alloc::Layout::new::<
                    TreeNode<'input, 'arena, Node, TF::Tok>,
                >())
            }
        } else {
            Ok(unsafe { &mut *ptr })
        }
    }

    /// Text representation of generated DFA for debugging purposes
    pub fn dump_dfa(&self) {
        dump_dfa(self)
    }
}

impl<'input, 'arena, Ext, Node, Input, TF> Drop for BaseParser<'input, 'arena, Ext, Node, Input, TF>
where
    'input: 'arena,
    Ext: ParserRecog<'input, 'arena, Self, TF::Tok> + 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
    Node: NodeKindType<'arena, TF::Tok>,
{
    fn drop(&mut self) {
        if self.global_cache_threshold == 0 {
            return;
        }

        let Some(interp) = self.interp.take() else {
            return;
        };
        let cache_bytes = interp.total_allocated_bytes();
        drop(interp);

        if cache_bytes > self.global_cache_threshold {
            self.atn_manager.reset_all();
        }
    }
}

/// Allows to safely cast listener back to user type
#[derive(Debug)]
pub struct ListenerId<T: ?Sized> {
    pub(crate) actual_id: usize,
    phantom: PhantomData<fn() -> T>,
}

impl<T: ?Sized> ListenerId<T> {
    #[allow(clippy::borrowed_box)]
    pub fn new(listener: &Box<T>) -> ListenerId<T> {
        ListenerId {
            actual_id: listener.as_ref() as *const T as *const () as usize,
            phantom: Default::default(),
        }
    }
}

impl<T> ListenerId<T> {
    unsafe fn into_listener<U: ?Sized>(self, boxed: Box<U>) -> Box<T> {
        Box::from_raw(Box::into_raw(boxed) as *mut T)
    }
}

#[cfg(test)]
mod tests {
    use super::{PrecedenceStack, INLINE_PRECEDENCE_CAP};

    #[test]
    fn precedence_stack_inline_and_overflow_roundtrip() {
        let mut stack = PrecedenceStack::new();
        assert_eq!(stack.top(), 0);
        assert!(stack.overflow.is_empty());

        for depth in 1..INLINE_PRECEDENCE_CAP {
            stack.push(depth as i32 * 10);
            assert_eq!(stack.top(), depth as i32 * 10);
            assert!(stack.overflow.is_empty());
        }

        // Cross into overflow storage and grow several entries beyond inline capacity.
        let total = INLINE_PRECEDENCE_CAP + 5;
        for depth in INLINE_PRECEDENCE_CAP..total {
            stack.push(depth as i32 * 10);
            assert_eq!(stack.top(), depth as i32 * 10);
        }
        assert_eq!(stack.overflow.len(), 5);

        // Pop back across the overflow/inline boundary down to the initial 0 sentinel.
        for depth in (1..total).rev() {
            assert_eq!(stack.top(), depth as i32 * 10);
            stack.pop();
        }
        assert_eq!(stack.top(), 0);
        assert!(stack.overflow.is_empty());

        // Popping the sentinel yields -1; extra pops stay at -1.
        stack.pop();
        assert_eq!(stack.top(), -1);
        stack.pop();
        assert_eq!(stack.top(), -1);

        // Pushing after empty works cleanly.
        stack.push(42);
        assert_eq!(stack.top(), 42);
        stack.pop();
        assert_eq!(stack.top(), -1);
    }
}
