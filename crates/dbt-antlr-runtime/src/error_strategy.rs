//! Error handling and recovery
use std::borrow::{Borrow, Cow};
use std::error::Error;
use std::fmt;
use std::fmt::{Display, Formatter};
use std::marker::PhantomData;
use std::sync::Arc;

use crate::atn::atn_simulator::IATNSimulator;
use crate::atn::atn_state::*;
use crate::atn::transition::RuleTransition;
use crate::char_stream::InputData;
use crate::dfa::ScopeExt;
use crate::errors::{
    ANTLRError, ANTLRErrorKind, FailedPredicateError, InputMisMatchError, NoViableAltError,
};
use crate::interval_set::{IntervalSet, IntervalSetBuf};
use crate::parser::Parser;
use crate::rule_context::RuleContext as _;
use crate::token::{Token, TOKEN_DEFAULT_CHANNEL, TOKEN_EOF, TOKEN_EPSILON, TOKEN_INVALID_TYPE};
use crate::token_factory::TokenFactory;
use crate::tree::{Tree as _, TreeNode};
use crate::utils::escape_whitespaces;

/// The interface for defining strategies to deal with syntax errors encountered
/// during a parse by ANTLR-generated parsers. We distinguish between three
/// different kinds of errors:
///  - The parser could not figure out which path to take in the ATN (none of
///    the available alternatives could possibly match)
///  - The current input does not match what we were looking for
///  - A predicate evaluated to false
///
/// Implementations of this interface should report syntax errors by calling [`Parser::notifyErrorListeners`]
///
/// [`Parser::notifyErrorListeners`]: crate::parser::Parser::notifyErrorListeners
pub trait ErrorStrategy<'input, 'arena, TF, P>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    P: Parser<'input, 'arena, TF>,
{
    ///Reset the error handler state for the specified `recognizer`.
    fn reset(&mut self, recognizer: &mut P);

    /// This method is called when an unexpected symbol is encountered during an
    /// inline match operation, such as `Parser::match`. If the error
    /// strategy successfully recovers from the match failure, this method
    /// returns the `Token` instance which should be treated as the
    /// successful result of the match.
    ///
    /// This method handles the consumption of any tokens - the caller should
    /// **not** call `Parser::consume` after a successful recovery.
    ///
    /// Note that the calling code will not report an error if this method
    /// returns successfully. The error strategy implementation is responsible
    /// for calling `Parser::notifyErrorListeners` as appropriate.
    ///
    /// Returns `ANTLRError` if can't recover from unexpected input symbol
    fn recover_inline(
        &mut self,
        recognizer: &mut P,
        state: i32,
    ) -> Result<&'arena TF::Tok, ANTLRError>;

    /// This method is called to recover from error `e`. This method is
    /// called after `ErrorStrategy::reportError` by the default error handler
    /// generated for a rule method.
    ///
    ///
    fn recover(&mut self, recognizer: &mut P, e: &ANTLRError) -> Result<(), ANTLRError>;

    /// This method provides the error handler with an opportunity to handle
    /// syntactic or semantic errors in the input stream before they result in a
    /// error.
    ///
    /// The generated code currently contains calls to `ErrorStrategy::sync` after
    /// entering the decision state of a closure block ({@code (...)*} or
    /// {@code (...)+}).</p>
    fn sync(&mut self, recognizer: &mut P, state: i32) -> Result<(), ANTLRError>;

    /// Tests whether or not {@code recognizer} is in the process of recovering
    /// from an error. In error recovery mode, `Parser::consume` will create
    /// `ErrorNode` leaf instead of `TerminalNode` one  
    fn in_error_recovery_mode(&mut self, recognizer: &mut P) -> bool;

    /// Report any kind of `ANTLRError`. This method is called by
    /// the default exception handler generated for a rule method.
    fn report_error(&mut self, recognizer: &mut P, e: &ANTLRError);

    /// This method is called when the parser successfully matches an input
    /// symbol.
    fn report_match(&mut self, recognizer: &mut P);
}

/// This is the default implementation of `ErrorStrategy` used for
/// error reporting and recovery in ANTLR parsers.
#[derive(Debug)]
pub struct DefaultErrorStrategy<'input, 'arena, TF, P>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    P: Parser<'input, 'arena, TF>,
{
    error_recovery_mode: bool,
    last_error_index: isize,
    last_error_states: Option<IntervalSetBuf>,
    next_tokens_state: i32,
    next_tokens_ctx: Option<&'arena TreeNode<'input, 'arena, P::Node, TF::Tok>>,
    pd: PhantomData<(TF, P)>,
}

impl<'input, 'arena, TF, P> Default for DefaultErrorStrategy<'input, 'arena, TF, P>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    P: Parser<'input, 'arena, TF>,
{
    fn default() -> Self {
        Self::new()
    }
}

impl<'input, 'arena, TF, P> DefaultErrorStrategy<'input, 'arena, TF, P>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    P: Parser<'input, 'arena, TF>,
{
    /// Creates new instance of `DefaultErrorStrategy`
    pub fn new() -> Self {
        Self {
            error_recovery_mode: false,
            last_error_index: -1,
            last_error_states: None,
            next_tokens_state: ATNSTATE_INVALID_STATE_NUMBER,
            next_tokens_ctx: None,
            pd: PhantomData,
        }
    }

    fn begin_error_condition(&mut self, _recognizer: &P) {
        self.error_recovery_mode = true;
    }

    #[inline(always)]
    fn end_error_condition(&mut self, _recognizer: &P) {
        if self.error_recovery_mode {
            self.end_error_condition_cold();
        }
    }

    #[cold]
    #[inline(never)]
    fn end_error_condition_cold(&mut self) {
        self.error_recovery_mode = false;
        self.last_error_index = -1;
        self.last_error_states = None;
    }

    fn report_no_viable_alternative(&self, recognizer: &mut P, e: &NoViableAltError) -> String {
        let input = if e.start_token.get_token_type() == TOKEN_EOF {
            "<EOF>".to_owned()
        } else {
            recognizer.get_input_stream_mut().get_text_from_interval(
                e.start_token.get_token_index(),
                e.base.offending_token.get_token_index(),
            )
        };

        format!("no viable alternative at input '{}'", input)
    }

    fn report_input_mismatch(&self, recognizer: &P, e: &InputMisMatchError) -> String {
        format!(
            "mismatched input {} expecting {}",
            self.get_token_error_display(&e.base.offending_token),
            e.base
                .get_expected_tokens(recognizer)
                .to_token_string(recognizer.get_vocabulary())
        )
    }

    fn report_failed_predicate(&self, recognizer: &P, e: &FailedPredicateError) -> String {
        format!(
            "rule {} {}",
            recognizer.get_rule_names()[recognizer.get_current_context().unwrap().get_rule_index()],
            e.base.message
        )
    }

    fn report_unwanted_token(&mut self, recognizer: &mut P, state: i32) {
        if self.in_error_recovery_mode(recognizer) {
            return;
        }

        self.begin_error_condition(recognizer);
        let expecting = self.get_expected_tokens(recognizer, state);
        let expecting = expecting.to_token_string(recognizer.get_vocabulary());
        let t = recognizer.get_current_token().borrow();
        let token_name = self.get_token_error_display(t);
        let msg = format!("extraneous input {} expecting {}", token_name, expecting);
        let t = t.get_token_index();
        recognizer.notify_error_listeners(msg, Some(t), None);
    }

    fn report_missing_token(&mut self, recognizer: &mut P, state: i32) {
        if self.in_error_recovery_mode(recognizer) {
            return;
        }

        self.begin_error_condition(recognizer);
        let expecting = self.get_expected_tokens(recognizer, state);
        let expecting = expecting.to_token_string(recognizer.get_vocabulary());
        let t = recognizer.get_current_token().borrow();
        let _token_name = self.get_token_error_display(t);
        let msg = format!(
            "missing {} at {}",
            expecting,
            self.get_token_error_display(t)
        );
        let t = t.get_token_index();
        recognizer.notify_error_listeners(msg, Some(t), None);
    }

    fn single_token_insertion(&mut self, recognizer: &mut P, state: i32) -> bool {
        let current_token = recognizer.get_input_stream_mut().la(1);

        let atn = recognizer.get_interpreter().atn();
        let current_state = atn.get_state(state);
        let next = current_state
            .get_transitions()
            .first()
            .unwrap()
            .get_target();
        let expect_at_ll2 = atn.next_tokens_in_ctx(next, recognizer.get_current_context());
        if expect_at_ll2.contains(current_token) {
            self.report_missing_token(recognizer, state);
            return true;
        }
        false
    }

    fn single_token_deletion(
        &mut self,
        recognizer: &mut P,
        state: i32,
    ) -> Result<Option<&'arena TF::Tok>, ANTLRError> {
        let next_token_type = recognizer.get_input_stream_mut().la(2);
        let expecting = self.get_expected_tokens(recognizer, state);
        if expecting.contains(next_token_type) {
            self.report_unwanted_token(recognizer, state);
            recognizer.consume(self)?;
            self.report_match(recognizer);
            let matched_symbol = recognizer.get_current_token();
            return Ok(Some(matched_symbol));
        }
        Ok(None)
    }

    fn get_missing_symbol(&self, recognizer: &mut P, state: i32) -> &'arena mut TF::Tok {
        let expected = self.get_expected_tokens(recognizer, state);
        let expected_token_type = expected.get_min().unwrap_or(TOKEN_INVALID_TYPE);
        let token_text = if expected_token_type == TOKEN_EOF {
            "<missing EOF>".to_owned()
        } else {
            format!(
                "<missing {}>",
                recognizer
                    .get_vocabulary()
                    .get_display_name(expected_token_type)
            )
        };

        let mut curr = recognizer.get_current_token().borrow();
        if curr.get_token_type() == TOKEN_EOF {
            curr = recognizer
                .get_input_stream()
                .run(|it| it.get((it.index() - 1).max(0)).borrow());
        }
        recognizer.get_token_factory().create_conjured(
            expected_token_type,
            token_text,
            TOKEN_DEFAULT_CHANNEL,
            curr,
        )
    }

    fn get_expected_tokens<'r>(&self, recognizer: &'r P, state: i32) -> Cow<'r, IntervalSet> {
        recognizer.get_expected_tokens(state)
    }

    fn get_token_error_display(&self, t: &dyn Token) -> String {
        let text = t.get_text().to_display();
        self.escape_ws_and_quote(&text)
    }

    fn escape_ws_and_quote(&self, s: &str) -> String {
        format!("'{}'", escape_whitespaces(s, false))
    }

    fn get_error_recovery_set(&self, recognizer: &P) -> IntervalSetBuf {
        let atn = recognizer.get_interpreter().atn();
        let mut ctx = recognizer.get_current_context();
        let mut recover_set = IntervalSetBuf::new();
        while let Some(c) = ctx {
            if c.get_invoking_state() < 0 {
                break;
            }

            let invoking_state = atn.get_state(c.get_invoking_state());
            let tr = invoking_state.get_transitions().first().unwrap();
            let tr = tr.try_as::<RuleTransition>().unwrap();
            let follow = atn.next_tokens::<TF::Tok>(&tr.follow_state);
            recover_set.add_set(follow);
            ctx = c.get_parent();
        }
        recover_set.remove_one(TOKEN_EPSILON);
        recover_set
    }

    fn consume_until(&mut self, recognizer: &mut P, set: &IntervalSet) -> Result<(), ANTLRError> {
        let mut ttype = recognizer.get_input_stream_mut().la(1);
        while ttype != TOKEN_EOF && !set.contains(ttype) {
            recognizer.consume(self)?;
            ttype = recognizer.get_input_stream_mut().la(1);
        }
        Ok(())
    }
}

impl<'input, 'arena, TF, P> ErrorStrategy<'input, 'arena, TF, P>
    for DefaultErrorStrategy<'input, 'arena, TF, P>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    P: Parser<'input, 'arena, TF>,
{
    fn reset(&mut self, recognizer: &mut P) {
        self.end_error_condition(recognizer)
    }

    #[cold]
    #[inline(never)]
    fn recover_inline(
        &mut self,
        recognizer: &mut P,
        state: i32,
    ) -> Result<&'arena TF::Tok, ANTLRError> {
        let t = self
            .single_token_deletion(recognizer, state)?
            .map(|it| it.to_owned());
        if let Some(t) = t {
            recognizer.consume(self)?;
            return Ok(t);
        }

        if self.single_token_insertion(recognizer, state) {
            return Ok(self.get_missing_symbol(recognizer, state));
        }

        if let Some(next_tokens_ctx) = &self.next_tokens_ctx {
            Err(ANTLRError::input_mismatch_with_state(
                recognizer,
                state,
                self.next_tokens_state,
                next_tokens_ctx,
            ))
        } else {
            Err(ANTLRError::input_mismatch(recognizer, state))
        }
    }

    #[cold]
    fn recover(&mut self, recognizer: &mut P, e: &ANTLRError) -> Result<(), ANTLRError> {
        let recovery_state = e.get_recovery_state().unwrap_or_else(|| {
            recognizer
                .get_current_context()
                .map_or(ATNSTATE_INVALID_STATE_NUMBER, |ctx| {
                    recognizer.get_interpreter().atn().rule_to_start_state[ctx.get_rule_index()]
                        .get_state_number()
                })
        });

        if self.last_error_index == recognizer.get_input_stream_mut().index()
            && self.last_error_states.is_some()
            && self
                .last_error_states
                .as_ref()
                .unwrap()
                .contains(recovery_state)
        {
            recognizer.consume(self)?;
        }

        self.last_error_index = recognizer.get_input_stream_mut().index();
        self.last_error_states
            .get_or_insert(IntervalSetBuf::new())
            .apply(|x| x.add_one(recovery_state));
        let follow_set = self.get_error_recovery_set(recognizer);
        self.consume_until(recognizer, &follow_set)?;
        Ok(())
    }

    fn sync(&mut self, recognizer: &mut P, state: i32) -> Result<(), ANTLRError> {
        if self.in_error_recovery_mode(recognizer) {
            return Ok(());
        }
        let next = recognizer.get_input_stream_mut().la(1);
        let state_ref = recognizer.get_interpreter().atn().make_state_ref(state);

        let next_tokens = recognizer
            .get_interpreter()
            .atn()
            .next_tokens::<TF::Tok>(&state_ref);

        if next_tokens.contains(next) {
            self.next_tokens_state = ATNSTATE_INVALID_STATE_NUMBER;
            self.next_tokens_ctx = None;
            return Ok(());
        }

        if next_tokens.contains(TOKEN_EPSILON) {
            if self.next_tokens_ctx.is_none() {
                self.next_tokens_state = state;
                self.next_tokens_ctx = recognizer.get_current_context();
            }
            return Ok(());
        }

        match state_ref.get_state_type_id() {
            ATNSTATE_BLOCK_START
            | ATNSTATE_PLUS_BLOCK_START
            | ATNSTATE_STAR_BLOCK_START
            | ATNSTATE_STAR_LOOP_ENTRY => {
                if self.single_token_deletion(recognizer, state)?.is_none() {
                    return Err(ANTLRError::input_mismatch(recognizer, state));
                }
            }
            ATNSTATE_PLUS_LOOP_BACK | ATNSTATE_STAR_LOOP_BACK => {
                self.report_unwanted_token(recognizer, state);
                let mut expecting = recognizer.get_expected_tokens(state).into_owned();
                expecting.add_set(&self.get_error_recovery_set(recognizer));
                self.consume_until(recognizer, &expecting)?;
            }
            _ => panic!("invalid ANTState type id"),
        }

        Ok(())
    }

    #[inline(always)]
    fn in_error_recovery_mode(&mut self, _recognizer: &mut P) -> bool {
        self.error_recovery_mode
    }

    fn report_error(&mut self, recognizer: &mut P, e: &ANTLRError) {
        if self.in_error_recovery_mode(recognizer) {
            return;
        }

        self.begin_error_condition(recognizer);
        let msg = match e.as_ref() {
            ANTLRErrorKind::NoAltError(e) => self.report_no_viable_alternative(recognizer, e),
            ANTLRErrorKind::InputMismatchError(e) => self.report_input_mismatch(recognizer, e),
            ANTLRErrorKind::PredicateError(e) => self.report_failed_predicate(recognizer, e),
            _ => e.to_string(),
        };
        let offending_token_index = e.get_offending_token().map(|it| it.get_token_index());
        recognizer.notify_error_listeners(msg, offending_token_index, Some(e))
    }

    #[inline(always)]
    fn report_match(&mut self, recognizer: &mut P) {
        self.end_error_condition(recognizer);
        //println!("matched token succesfully {}", recognizer.get_input_stream().la(1))
    }
}

/// This implementation of `ANTLRErrorStrategy` responds to syntax errors
/// by immediately canceling the parse operation with a
/// `ParseCancellationException`. The implementation ensures that the
/// [`ParserRuleContext.exception`] field is set for all parse tree nodes
/// that were not completed prior to encountering the error.
///
/// <p> This error strategy is useful in the following scenarios.</p>
///
///  - Two-stage parsing: This error strategy allows the first stage of
///    two-stage parsing to immediately terminate if an error is encountered,
///    and immediately fall back to the second stage. In addition to avoiding
///    wasted work by attempting to recover from errors here, the empty
///    implementation of `sync` improves the performance of the first stage.
///  - Silent validation: When syntax errors are not being reported or logged,
///    and the parse result is simply ignored if errors occur, the
///    `BailErrorStrategy` avoids wasting work on recovering from errors when
///    the result will be ignored either way.
///
/// # Usage
/// ```ignore
/// use dbt_antlr_runtime::error_strategy::BailErrorStrategy;
/// myparser.err_handler = BailErrorStrategy::new();
/// ```
///
/// [`ParserRuleContext.exception`]: todo
/// */
#[derive(Default, Debug)]
pub struct BailErrorStrategy<'input, 'arena, TF, P>(DefaultErrorStrategy<'input, 'arena, TF, P>)
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    P: Parser<'input, 'arena, TF>;

impl<'input, 'arena, TF, P> BailErrorStrategy<'input, 'arena, TF, P>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    P: Parser<'input, 'arena, TF>,
{
    /// Creates new instance of `BailErrorStrategy`
    pub fn new() -> Self {
        Self(DefaultErrorStrategy::new())
    }

    fn process_error(&self, recognizer: &mut P, e: &ANTLRError) -> ANTLRError {
        let mut ctx = recognizer.get_current_context();
        let _: Option<()> = (|| loop {
            ctx?.set_exception(e.clone(), recognizer.get_arena());
            ctx = ctx.unwrap().get_parent()
        })();
        ANTLRError::fall_through(Arc::new(ParseCancelledError(e.clone())))
    }
}

/// `ANTLRError::FallThrough` Error returned `BailErrorStrategy` to bail out from parsing
#[derive(Debug)]
pub struct ParseCancelledError(ANTLRError);

impl Error for ParseCancelledError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.0)
    }
}

impl Display for ParseCancelledError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str("ParseCancelledError, caused by ")?;
        self.0.fmt(f)
    }
}

impl<'input, 'arena, TF, P> ErrorStrategy<'input, 'arena, TF, P>
    for BailErrorStrategy<'input, 'arena, TF, P>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    P: Parser<'input, 'arena, TF>,
{
    #[inline(always)]
    fn reset(&mut self, recognizer: &mut P) {
        self.0.reset(recognizer)
    }

    #[cold]
    fn recover_inline(
        &mut self,
        recognizer: &mut P,
        state: i32,
    ) -> Result<&'arena TF::Tok, ANTLRError> {
        let err = ANTLRError::input_mismatch(recognizer, state);

        Err(self.process_error(recognizer, &err))
    }

    #[cold]
    fn recover(&mut self, recognizer: &mut P, e: &ANTLRError) -> Result<(), ANTLRError> {
        Err(self.process_error(recognizer, e))
    }

    #[inline(always)]
    fn sync(&mut self, _recognizer: &mut P, _state: i32) -> Result<(), ANTLRError> {
        /* empty */
        Ok(())
    }

    #[inline(always)]
    fn in_error_recovery_mode(&mut self, recognizer: &mut P) -> bool {
        self.0.in_error_recovery_mode(recognizer)
    }

    #[inline(always)]
    fn report_error(&mut self, recognizer: &mut P, e: &ANTLRError) {
        self.0.report_error(recognizer, e)
    }

    #[inline(always)]
    fn report_match(&mut self, _recognizer: &mut P) {}
}

enum ErrorStrategyRepr<'input, 'arena, TF, P>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    P: Parser<'input, 'arena, TF>,
{
    Default(DefaultErrorStrategy<'input, 'arena, TF, P>),
    Custom { data: *mut (), vtable: *const () },
}

/// Internal error-strategy wrapper that stores `DefaultErrorStrategy` inline
/// and type-erases custom boxed strategies covariantly over `'input`.
///
/// NOTE: this is an *internal* type, declared public only because generated
/// parsers hold it as a field.
pub struct ErrorStrategyDelegate<'input, 'arena, TF, P>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    P: Parser<'input, 'arena, TF>,
{
    repr: ErrorStrategyRepr<'input, 'arena, TF, P>,

    // Invariant over 'arena, covariant over 'input, TF, P
    _marker: PhantomData<(&'input (), *mut &'arena (), TF, P)>,
}

impl<'input, 'arena, TF, P> fmt::Debug for ErrorStrategyDelegate<'input, 'arena, TF, P>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    P: Parser<'input, 'arena, TF>,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match &self.repr {
            ErrorStrategyRepr::Default(s) => f
                .debug_struct("ErrorStrategyDelegate")
                .field("kind", &"default")
                .field("error_recovery_mode", &s.error_recovery_mode)
                .finish_non_exhaustive(),
            ErrorStrategyRepr::Custom { data, .. } => f
                .debug_struct("ErrorStrategyDelegate")
                .field("data", data)
                .finish_non_exhaustive(),
        }
    }
}

impl<'input, 'arena, TF, P> ErrorStrategyDelegate<'input, 'arena, TF, P>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    P: Parser<'input, 'arena, TF>,
{
    /// Creates an inline `DefaultErrorStrategy` delegate with no heap allocation.
    #[inline]
    pub fn new_default() -> Self {
        Self {
            repr: ErrorStrategyRepr::Default(DefaultErrorStrategy::new()),
            _marker: PhantomData,
        }
    }

    /// # Safety
    ///
    /// This is an internal type that is only meant to be constructed by
    /// generated code, NOT for public consumption.
    pub unsafe fn new(s: Box<dyn ErrorStrategy<'input, 'arena, TF, P> + 'arena>) -> Self {
        let raw = Box::into_raw(s);
        // SAFETY: *mut dyn Trait is a fat pointer (data_ptr, vtable_ptr).
        let (data, vtable): (*mut (), *const ()) = unsafe { std::mem::transmute(raw) };
        Self {
            repr: ErrorStrategyRepr::Custom { data, vtable },
            _marker: PhantomData,
        }
    }

    #[inline(always)]
    unsafe fn custom_as_mut_dyn<'a>(
        data: *mut (),
        vtable: *const (),
    ) -> &'a mut (dyn ErrorStrategy<'input, 'arena, TF, P> + 'arena) {
        // SAFETY: the [ErrorStrategy] trait is covariant over 'input and
        // 'arena, and the caller holds `&mut self` for the lifetime of the call.
        std::mem::transmute((data, vtable))
    }

    /// Reports and recovers from a rule error, or returns unrecoverable errors.
    #[cold]
    #[inline(never)]
    pub fn handle_rule_error(
        &mut self,
        recognizer: &mut P,
        e: ANTLRError,
    ) -> Result<(), ANTLRError> {
        if !e.is_recoverable() {
            return Err(e);
        }
        self.report_error(recognizer, &e);
        self.recover(recognizer, &e)
    }
}

impl<'input, 'arena, TF, P> Drop for ErrorStrategyDelegate<'input, 'arena, TF, P>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    P: Parser<'input, 'arena, TF>,
{
    fn drop(&mut self) {
        if let ErrorStrategyRepr::Custom { data, vtable } = self.repr {
            unsafe {
                drop(Box::from_raw(Self::custom_as_mut_dyn(data, vtable)));
            }
        }
    }
}

impl<'input, 'arena, TF, P> ErrorStrategy<'input, 'arena, TF, P>
    for ErrorStrategyDelegate<'input, 'arena, TF, P>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    P: Parser<'input, 'arena, TF>,
{
    #[inline(always)]
    fn reset(&mut self, recognizer: &mut P) {
        match &mut self.repr {
            ErrorStrategyRepr::Default(s) => s.reset(recognizer),
            ErrorStrategyRepr::Custom { data, vtable } => {
                unsafe { Self::custom_as_mut_dyn(*data, *vtable) }.reset(recognizer)
            }
        }
    }

    #[inline(always)]
    fn recover_inline(
        &mut self,
        recognizer: &mut P,
        state: i32,
    ) -> Result<&'arena TF::Tok, ANTLRError> {
        match &mut self.repr {
            ErrorStrategyRepr::Default(s) => s.recover_inline(recognizer, state),
            ErrorStrategyRepr::Custom { data, vtable } => {
                unsafe { Self::custom_as_mut_dyn(*data, *vtable) }.recover_inline(recognizer, state)
            }
        }
    }

    #[inline(always)]
    fn recover(&mut self, recognizer: &mut P, e: &ANTLRError) -> Result<(), ANTLRError> {
        match &mut self.repr {
            ErrorStrategyRepr::Default(s) => s.recover(recognizer, e),
            ErrorStrategyRepr::Custom { data, vtable } => {
                unsafe { Self::custom_as_mut_dyn(*data, *vtable) }.recover(recognizer, e)
            }
        }
    }

    #[inline(always)]
    fn sync(&mut self, recognizer: &mut P, state: i32) -> Result<(), ANTLRError> {
        match &mut self.repr {
            ErrorStrategyRepr::Default(s) => s.sync(recognizer, state),
            ErrorStrategyRepr::Custom { data, vtable } => {
                unsafe { Self::custom_as_mut_dyn(*data, *vtable) }.sync(recognizer, state)
            }
        }
    }

    #[inline(always)]
    fn in_error_recovery_mode(&mut self, recognizer: &mut P) -> bool {
        match &mut self.repr {
            ErrorStrategyRepr::Default(s) => s.in_error_recovery_mode(recognizer),
            ErrorStrategyRepr::Custom { data, vtable } => {
                unsafe { Self::custom_as_mut_dyn(*data, *vtable) }
                    .in_error_recovery_mode(recognizer)
            }
        }
    }

    #[inline(always)]
    fn report_error(&mut self, recognizer: &mut P, e: &ANTLRError) {
        match &mut self.repr {
            ErrorStrategyRepr::Default(s) => s.report_error(recognizer, e),
            ErrorStrategyRepr::Custom { data, vtable } => {
                unsafe { Self::custom_as_mut_dyn(*data, *vtable) }.report_error(recognizer, e)
            }
        }
    }

    #[inline(always)]
    fn report_match(&mut self, recognizer: &mut P) {
        match &mut self.repr {
            ErrorStrategyRepr::Default(s) => s.report_match(recognizer),
            ErrorStrategyRepr::Custom { data, vtable } => {
                unsafe { Self::custom_as_mut_dyn(*data, *vtable) }.report_match(recognizer)
            }
        }
    }
}
