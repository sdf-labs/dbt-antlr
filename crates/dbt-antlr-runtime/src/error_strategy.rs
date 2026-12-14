//! Error handling and recovery
use std::borrow::{Borrow, Cow};
use std::collections::HashSet;
use std::error::Error;
use std::fmt;
use std::fmt::{Display, Formatter};
use std::marker::PhantomData;
use std::sync::Arc;

use crate::atn::atn_simulator::IATNSimulator;
use crate::atn::atn_state::*;
use crate::atn::transition::RuleTransition;
use crate::atn::ATN;
use crate::char_stream::InputData;
use crate::dfa::ScopeExt;
use crate::errors::{
    ANTLRError, ANTLRErrorKind, FailedPredicateError, InputMisMatchError, NoViableAltError,
};
use crate::interval_set::{IntervalSet, IntervalSetBuf};
use crate::parser::Parser;
use crate::parser_rule_context::ParserRuleContext;
use crate::rule_context::RuleContext;
use crate::token::{
    Token, TOKEN_DEFAULT_CHANNEL, TOKEN_EOF, TOKEN_EPSILON, TOKEN_INVALID_TYPE,
    TOKEN_MIN_USER_TOKEN_TYPE,
};
use crate::token_factory::TokenFactory;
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
pub trait ErrorStrategy<'input, 'arena, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
{
    ///Reset the error handler state for the specified `recognizer`.
    fn reset(&mut self, recognizer: &mut dyn Parser<'input, 'arena, TF>);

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
        recognizer: &mut dyn Parser<'input, 'arena, TF>,
        state: i32,
    ) -> Result<&'arena TF::Tok, ANTLRError>;

    /// This method is called to recover from error `e`. This method is
    /// called after `ErrorStrategy::reportError` by the default error handler
    /// generated for a rule method.
    ///
    ///
    fn recover(
        &mut self,
        recognizer: &mut dyn Parser<'input, 'arena, TF>,
        e: &ANTLRError,
    ) -> Result<(), ANTLRError>;

    /// This method provides the error handler with an opportunity to handle
    /// syntactic or semantic errors in the input stream before they result in
    /// an error.
    ///
    /// # Calling convention
    ///
    /// Normally, this method is only called when the parser has determined that
    /// the input will not match the grammar, and is about to enter an error
    /// state:
    ///
    /// - after a failed prediction at `state`,
    /// - after an LL(1) mismatch at `state`,
    /// - at a skip or a loop exit on a token outside the follow set.
    ///
    /// *However*, this behavior should be understood as only an optimization,
    /// NOT an API contract -- a parser may call this method before each
    /// decision, at its discretion. As such, implementations must expect to be
    /// called when current token can legitimately continue at `state` (in which
    /// case it should generally be a no-op).
    ///
    /// # Return value
    ///
    /// An implementation should return `Ok(true)` when the recovery consumed
    /// one or more tokens, which instructs the parser to evaluate the decision
    /// at `state` again. Otherwise, it should return `Ok(false)` when it did
    /// not change the input. Note: do NOT return `Ok(true)` without a consumed
    /// token: that leads to an infinite loop.
    fn sync(
        &mut self,
        recognizer: &mut dyn Parser<'input, 'arena, TF>,
        state: i32,
    ) -> Result<bool, ANTLRError>;

    /// Tests whether or not {@code recognizer} is in the process of recovering
    /// from an error. In error recovery mode, `Parser::consume` will create
    /// `ErrorNode` leaf instead of `TerminalNode` one  
    fn in_error_recovery_mode(&mut self, recognizer: &mut dyn Parser<'input, 'arena, TF>) -> bool;

    /// Report any kind of `ANTLRError`. This method is called by
    /// the default exception handler generated for a rule method.
    fn report_error(&mut self, recognizer: &mut dyn Parser<'input, 'arena, TF>, e: &ANTLRError);

    /// This method is called when the parser successfully matches an input
    /// symbol.
    fn report_match(&mut self, recognizer: &mut dyn Parser<'input, 'arena, TF>);

    /// Calls [`Self::report_match`] with a concrete parser type.
    ///
    /// The parser calls this form for each matched token. An implementation
    /// can override it with a form that does not convert `recognizer` to a
    /// `dyn Parser`.
    #[doc(hidden)]
    #[inline(always)]
    fn report_match_for<P>(&mut self, recognizer: &mut P)
    where
        Self: Sized,
        P: Parser<'input, 'arena, TF> + ?Sized,
    {
        self.report_match(recognizer.as_dyn_parser_mut())
    }

    /// Calls [`Self::in_error_recovery_mode`] with a concrete parser type
    /// (see [`Self::report_match_for`]).
    #[doc(hidden)]
    #[inline(always)]
    fn in_error_recovery_mode_for<P>(&mut self, recognizer: &mut P) -> bool
    where
        Self: Sized,
        P: Parser<'input, 'arena, TF> + ?Sized,
    {
        self.in_error_recovery_mode(recognizer.as_dyn_parser_mut())
    }

    /// Moves the state out of this strategy if it is a [`BailErrorStrategy`].
    ///
    /// [`ErrorStrategyDelegate`] stores a `BailErrorStrategy` inline, so that
    /// a matched token does not call the strategy through a vtable.
    #[doc(hidden)]
    fn take_bail(&mut self) -> Option<BailErrorStrategy<'input, 'arena, TF>> {
        None
    }
}

/// This is the default implementation of `ErrorStrategy` used for
/// error reporting and recovery in ANTLR parsers.
#[derive(Debug)]
pub struct DefaultErrorStrategy<'input, 'arena, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
{
    error_recovery_mode: bool,
    last_error_index: isize,
    last_error_states: Option<IntervalSetBuf>,
    pd: PhantomData<(&'arena &'input (), TF)>,
}

impl<'input, 'arena, TF> Default for DefaultErrorStrategy<'input, 'arena, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
{
    fn default() -> Self {
        Self::new()
    }
}

impl<'input, 'arena, TF> DefaultErrorStrategy<'input, 'arena, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
{
    /// Creates new instance of `DefaultErrorStrategy`
    pub fn new() -> Self {
        Self {
            error_recovery_mode: false,
            last_error_index: -1,
            last_error_states: None,
            pd: PhantomData,
        }
    }

    fn begin_error_condition(&mut self) {
        self.error_recovery_mode = true;
    }

    #[inline(always)]
    fn end_error_condition(&mut self) {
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

    fn report_no_viable_alternative(
        &self,
        recognizer: &mut dyn Parser<'input, 'arena, TF>,
        e: &NoViableAltError,
    ) -> String {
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

    fn report_input_mismatch(
        &self,
        recognizer: &dyn Parser<'input, 'arena, TF>,
        e: &InputMisMatchError,
    ) -> String {
        format!(
            "mismatched input {} expecting {}",
            self.get_token_error_display(&e.base.offending_token),
            e.base
                .get_expected_tokens(recognizer)
                .to_token_string(recognizer.get_vocabulary())
        )
    }

    fn report_failed_predicate(
        &self,
        recognizer: &dyn Parser<'input, 'arena, TF>,
        e: &FailedPredicateError,
    ) -> String {
        format!(
            "rule {} {}",
            recognizer.get_rule_names()[recognizer.get_current_context().unwrap().get_rule_index()],
            e.base.message
        )
    }

    fn report_unwanted_token(
        &mut self,
        recognizer: &mut dyn Parser<'input, 'arena, TF>,
        state: i32,
    ) {
        if self.in_error_recovery_mode(recognizer) {
            return;
        }

        self.begin_error_condition();
        let expecting = self.get_expected_tokens(recognizer, state);
        let expecting = expecting.to_token_string(recognizer.get_vocabulary());
        let t = recognizer.get_current_token().borrow();
        let token_name = self.get_token_error_display(t);
        let msg = format!("extraneous input {} expecting {}", token_name, expecting);
        let t = t.get_token_index();
        recognizer.notify_error_listeners(msg, Some(t), None);
    }

    fn report_missing_token(
        &mut self,
        recognizer: &mut dyn Parser<'input, 'arena, TF>,
        state: i32,
    ) {
        if self.in_error_recovery_mode(recognizer) {
            return;
        }

        self.begin_error_condition();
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

    fn single_token_insertion(
        &mut self,
        recognizer: &mut dyn Parser<'input, 'arena, TF>,
        state: i32,
    ) -> bool {
        let current_token = recognizer.get_input_stream_mut().la(1);

        let atn = recognizer.get_interpreter().atn();
        let current_state = atn.get_state(state);
        let next = current_state
            .get_transitions()
            .first()
            .unwrap()
            .get_target();
        let ctx = recognizer.get_current_context().map(|ctx| ctx as _);
        let expect_at_ll2 = atn.next_tokens_in_ctx(next, ctx);
        if expect_at_ll2.contains(current_token) {
            self.report_missing_token(recognizer, state);
            return true;
        }
        false
    }

    fn single_token_deletion(
        &mut self,
        recognizer: &mut dyn Parser<'input, 'arena, TF>,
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

    fn get_missing_symbol(
        &self,
        recognizer: &mut dyn Parser<'input, 'arena, TF>,
        state: i32,
    ) -> &'arena mut TF::Tok {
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

    fn get_expected_tokens<'r>(
        &self,
        recognizer: &'r dyn Parser<'input, 'arena, TF>,
        state: i32,
    ) -> Cow<'r, IntervalSet> {
        recognizer.get_expected_tokens(state)
    }

    fn get_token_error_display(&self, t: &dyn Token) -> String {
        let text = t.get_text().to_display();
        self.escape_ws_and_quote(&text)
    }

    fn escape_ws_and_quote(&self, s: &str) -> String {
        format!("'{}'", escape_whitespaces(s, false))
    }

    fn get_error_recovery_set(
        &self,
        recognizer: &dyn Parser<'input, 'arena, TF>,
    ) -> IntervalSetBuf {
        let atn = recognizer.get_interpreter().atn();
        let mut ctx: Option<&dyn RuleContext> =
            recognizer.get_current_context().map(|ctx| ctx as _);
        let mut recover_set = IntervalSetBuf::new();
        while let Some(c) = ctx {
            if c.get_invoking_state() < 0 {
                break;
            }

            let invoking_state = atn.get_state(c.get_invoking_state());
            let tr = invoking_state.get_transitions().first().unwrap();
            let tr = tr.try_as::<RuleTransition>().unwrap();
            let follow = atn.next_tokens(&tr.follow_state);
            recover_set.add_set(follow);
            ctx = c.get_parent_ctx();
        }
        recover_set.remove_one(TOKEN_EPSILON);
        recover_set
    }

    fn consume_until(
        &mut self,
        recognizer: &mut dyn Parser<'input, 'arena, TF>,
        set: &IntervalSet,
    ) -> Result<(), ANTLRError> {
        let mut ttype = recognizer.get_input_stream_mut().la(1);
        while ttype != TOKEN_EOF && !set.contains(ttype) {
            recognizer.consume(self)?;
            ttype = recognizer.get_input_stream_mut().la(1);
        }
        Ok(())
    }

    /// Finds the subrule that an "eager" sync (i.e. one that is called before
    /// each decision) would record before the failed match at `state`.
    ///
    /// A skipped subrule adds its tokens to the expected tokens of the
    /// mismatch. For example, with
    ///
    /// ```ignore
    /// s : r ';' ;
    /// r : 'a' 'b'? ;
    /// ```
    ///
    /// , the error input `a +` should expect `{'b', ';'}`.
    ///
    /// After the last consumed token, an eager sync would record the first
    /// decision where the current token cannot continue and the subrule can end
    /// the rule. It drops that record at each decision that can consume the
    /// current token. This function rebuilds the record from the right spine of
    /// the parse tree: it splits the parse after the last consumed token into
    /// one segment for each context on the spine, then replays the segments in
    /// parse order.
    #[cold]
    #[inline(never)]
    fn skipped_subrule(
        &self,
        recognizer: &mut dyn Parser<'input, 'arena, TF>,
        state: i32,
    ) -> Option<SkippedSubrule<'input, 'arena>> {
        if self.error_recovery_mode {
            return None;
        }
        let atn = recognizer.get_interpreter().atn();
        let token = recognizer.get_input_stream_mut().la(1);
        let current = atn.make_state_ref(state);
        let segments = parse_segments(
            atn,
            recognizer.get_current_context()?,
            current,
            recognizer
                .get_input_stream_mut()
                .lt(-1)
                .map(|token| token.get_token_index()),
        );
        // At a state inside a rule, a skipped subrule must add a token that the
        // segment end does not expect. At a rule stop state, every token of the
        // rule adds to the expected tokens.
        let adds = |candidate: &ATNStateRef, end: &ATNStateRef| {
            let mut added = atn.next_tokens(candidate).to_owned();
            added.remove_one(TOKEN_EPSILON);
            if end.get_state_type_id() != ATNSTATE_RULE_STOP {
                added.substract(atn.next_tokens(end));
            }
            added.length() > 0
        };
        let mut skipped = None;
        for segment in segments.iter().rev() {
            if atn.next_tokens(&segment.start).contains(token) {
                // A decision of the segment expected the current token, so the
                // first later decision that cannot take it starts a new record.
                skipped = mismatch_frontier(atn, segment.start, segment.end, token)
                    .filter(|frontier| adds(frontier, &segment.end))
                    .map(|frontier| SkippedSubrule {
                        state: frontier,
                        ctx: segment.ctx,
                    });
            } else if skipped.is_none() && adds(&segment.start, &segment.end) {
                skipped = Some(SkippedSubrule {
                    state: segment.start,
                    ctx: segment.ctx,
                });
            }
        }
        skipped
    }
}

impl<'input, 'arena, TF> ErrorStrategy<'input, 'arena, TF>
    for DefaultErrorStrategy<'input, 'arena, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
{
    fn reset(&mut self, _recognizer: &mut dyn Parser<'input, 'arena, TF>) {
        self.end_error_condition()
    }

    #[cold]
    #[inline(never)]
    fn recover_inline(
        &mut self,
        recognizer: &mut dyn Parser<'input, 'arena, TF>,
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

        match self.skipped_subrule(recognizer, state) {
            Some(skipped) => Err(ANTLRError::input_mismatch_with_state(
                recognizer,
                state,
                skipped.state.get_state_number(),
                skipped.ctx,
            )),
            None => Err(ANTLRError::input_mismatch(recognizer, state)),
        }
    }

    #[cold]
    fn recover(
        &mut self,
        recognizer: &mut dyn Parser<'input, 'arena, TF>,
        e: &ANTLRError,
    ) -> Result<(), ANTLRError> {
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

    #[cold]
    fn sync(
        &mut self,
        recognizer: &mut dyn Parser<'input, 'arena, TF>,
        state: i32,
    ) -> Result<bool, ANTLRError> {
        if self.in_error_recovery_mode(recognizer) {
            return Ok(false);
        }
        let next = recognizer.get_input_stream_mut().la(1);
        let atn = recognizer.get_interpreter().atn();
        let state_ref = atn.make_state_ref(state);
        let next_tokens = atn.next_tokens(&state_ref);
        if next_tokens.contains(next) || next_tokens.contains(TOKEN_EPSILON) {
            return Ok(false);
        }

        match state_ref.get_state_type_id() {
            ATNSTATE_BLOCK_START
            | ATNSTATE_PLUS_BLOCK_START
            | ATNSTATE_STAR_BLOCK_START
            | ATNSTATE_STAR_LOOP_ENTRY => {
                if self.single_token_deletion(recognizer, state)?.is_none() {
                    return Err(ANTLRError::input_mismatch(recognizer, state));
                }
                Ok(true)
            }
            ATNSTATE_PLUS_LOOP_BACK | ATNSTATE_STAR_LOOP_BACK => {
                self.report_unwanted_token(recognizer, state);
                let mut expecting = recognizer.get_expected_tokens(state).into_owned();
                expecting.add_set(&self.get_error_recovery_set(recognizer));
                let start = recognizer.get_input_stream_mut().index();
                self.consume_until(recognizer, &expecting)?;
                Ok(recognizer.get_input_stream_mut().index() != start)
            }
            _ => Ok(false),
        }
    }

    #[inline(always)]
    fn in_error_recovery_mode(&mut self, _recognizer: &mut dyn Parser<'input, 'arena, TF>) -> bool {
        self.error_recovery_mode
    }

    fn report_error(&mut self, recognizer: &mut dyn Parser<'input, 'arena, TF>, e: &ANTLRError) {
        if self.in_error_recovery_mode(recognizer) {
            return;
        }

        self.begin_error_condition();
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
    fn report_match(&mut self, _recognizer: &mut dyn Parser<'input, 'arena, TF>) {
        self.end_error_condition();
    }

    #[inline(always)]
    fn report_match_for<P>(&mut self, _recognizer: &mut P)
    where
        P: Parser<'input, 'arena, TF> + ?Sized,
    {
        self.end_error_condition();
    }

    #[inline(always)]
    fn in_error_recovery_mode_for<P>(&mut self, _recognizer: &mut P) -> bool
    where
        P: Parser<'input, 'arena, TF> + ?Sized,
    {
        self.error_recovery_mode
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
///    and immediately fall back to the second stage. This avoids wasted work
///    on a recovery from errors in the first stage.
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
pub struct BailErrorStrategy<'input, 'arena, TF>(DefaultErrorStrategy<'input, 'arena, TF>)
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena;

impl<'input, 'arena, TF> BailErrorStrategy<'input, 'arena, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
{
    /// Creates new instance of `BailErrorStrategy`
    pub fn new() -> Self {
        Self(DefaultErrorStrategy::new())
    }

    fn process_error(
        &self,
        _recognizer: &mut dyn Parser<'input, 'arena, TF>,
        e: &ANTLRError,
    ) -> ANTLRError {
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

impl<'input, 'arena, TF> ErrorStrategy<'input, 'arena, TF> for BailErrorStrategy<'input, 'arena, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
{
    #[inline(always)]
    fn reset(&mut self, recognizer: &mut dyn Parser<'input, 'arena, TF>) {
        self.0.reset(recognizer)
    }

    #[cold]
    fn recover_inline(
        &mut self,
        recognizer: &mut dyn Parser<'input, 'arena, TF>,
        state: i32,
    ) -> Result<&'arena TF::Tok, ANTLRError> {
        let err = ANTLRError::input_mismatch(recognizer, state);

        Err(self.process_error(recognizer, &err))
    }

    #[cold]
    fn recover(
        &mut self,
        recognizer: &mut dyn Parser<'input, 'arena, TF>,
        e: &ANTLRError,
    ) -> Result<(), ANTLRError> {
        Err(self.process_error(recognizer, e))
    }

    #[inline(always)]
    fn sync(
        &mut self,
        _recognizer: &mut dyn Parser<'input, 'arena, TF>,
        _state: i32,
    ) -> Result<bool, ANTLRError> {
        Ok(false)
    }

    #[inline(always)]
    fn in_error_recovery_mode(&mut self, recognizer: &mut dyn Parser<'input, 'arena, TF>) -> bool {
        self.0.in_error_recovery_mode(recognizer)
    }

    #[inline(always)]
    fn report_error(&mut self, recognizer: &mut dyn Parser<'input, 'arena, TF>, e: &ANTLRError) {
        self.0.report_error(recognizer, e)
    }

    #[inline(always)]
    fn report_match(&mut self, _recognizer: &mut dyn Parser<'input, 'arena, TF>) {}

    fn take_bail(&mut self) -> Option<BailErrorStrategy<'input, 'arena, TF>> {
        Some(std::mem::replace(self, Self::new()))
    }
}

enum ErrorStrategyRepr<'input, 'arena, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
{
    Default(DefaultErrorStrategy<'input, 'arena, TF>),
    Bail(BailErrorStrategy<'input, 'arena, TF>),
    Custom { data: *mut (), vtable: *const () },
}

/// Internal error-strategy wrapper that stores `DefaultErrorStrategy` and
/// `BailErrorStrategy` inline and type-erases custom boxed strategies
/// covariantly over `'input`.
///
/// NOTE: this is an *internal* type, declared public only because generated
/// parsers hold it as a field.
pub struct ErrorStrategyDelegate<'input, 'arena, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
{
    repr: ErrorStrategyRepr<'input, 'arena, TF>,

    // Invariant over 'arena, covariant over 'input, TF
    _marker: PhantomData<(&'input (), *mut &'arena (), TF)>,
}

impl<'input, 'arena, TF> fmt::Debug for ErrorStrategyDelegate<'input, 'arena, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match &self.repr {
            ErrorStrategyRepr::Default(s) => f
                .debug_struct("ErrorStrategyDelegate")
                .field("kind", &"default")
                .field("error_recovery_mode", &s.error_recovery_mode)
                .finish_non_exhaustive(),
            ErrorStrategyRepr::Bail(s) => f
                .debug_struct("ErrorStrategyDelegate")
                .field("kind", &"bail")
                .field("error_recovery_mode", &s.0.error_recovery_mode)
                .finish_non_exhaustive(),
            ErrorStrategyRepr::Custom { data, .. } => f
                .debug_struct("ErrorStrategyDelegate")
                .field("data", data)
                .finish_non_exhaustive(),
        }
    }
}

impl<'input, 'arena, TF> ErrorStrategyDelegate<'input, 'arena, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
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
    pub unsafe fn new(mut s: Box<dyn ErrorStrategy<'input, 'arena, TF> + 'arena>) -> Self {
        if let Some(bail) = s.take_bail() {
            return Self {
                repr: ErrorStrategyRepr::Bail(bail),
                _marker: PhantomData,
            };
        }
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
    ) -> &'a mut (dyn ErrorStrategy<'input, 'arena, TF> + 'arena) {
        // SAFETY: the [ErrorStrategy] trait is covariant over 'input and
        // 'arena, and the caller holds `&mut self` for the lifetime of the call.
        std::mem::transmute((data, vtable))
    }

    /// Reports and recovers from a rule error, or returns unrecoverable errors.
    ///
    /// Generated parsers call this method and the methods below with their
    /// concrete parser type. These methods convert the parser with
    /// [`Parser::as_dyn_parser_mut`] before they call the [`ErrorStrategy`]
    /// methods. Thus the generated code does not make its own vtable for the
    /// parser type.
    #[inline]
    pub fn handle_rule_error<P>(
        &mut self,
        recognizer: &mut P,
        e: ANTLRError,
    ) -> Result<(), ANTLRError>
    where
        P: Parser<'input, 'arena, TF> + ?Sized,
    {
        self.handle_rule_error_dyn(recognizer.as_dyn_parser_mut(), e)
    }

    #[cold]
    #[inline(never)]
    fn handle_rule_error_dyn(
        &mut self,
        recognizer: &mut dyn Parser<'input, 'arena, TF>,
        e: ANTLRError,
    ) -> Result<(), ANTLRError> {
        if !e.is_recoverable() {
            return Err(e);
        }
        ErrorStrategy::report_error(self, recognizer, &e);
        ErrorStrategy::recover(self, recognizer, &e)
    }

    /// Calls [`ErrorStrategy::sync`] (see [`Self::handle_rule_error`]).
    #[inline]
    pub fn sync<P>(&mut self, recognizer: &mut P, state: i32) -> Result<bool, ANTLRError>
    where
        P: Parser<'input, 'arena, TF> + ?Sized,
    {
        ErrorStrategy::sync(self, recognizer.as_dyn_parser_mut(), state)
    }

    /// Calls [`ErrorStrategy::recover_inline`] (see [`Self::handle_rule_error`]).
    #[inline]
    pub fn recover_inline<P>(
        &mut self,
        recognizer: &mut P,
        state: i32,
    ) -> Result<&'arena TF::Tok, ANTLRError>
    where
        P: Parser<'input, 'arena, TF> + ?Sized,
    {
        ErrorStrategy::recover_inline(self, recognizer.as_dyn_parser_mut(), state)
    }

    /// Calls [`ErrorStrategy::recover`] (see [`Self::handle_rule_error`]).
    #[inline]
    pub fn recover<P>(&mut self, recognizer: &mut P, e: &ANTLRError) -> Result<(), ANTLRError>
    where
        P: Parser<'input, 'arena, TF> + ?Sized,
    {
        ErrorStrategy::recover(self, recognizer.as_dyn_parser_mut(), e)
    }

    /// Calls [`ErrorStrategy::report_error`] (see [`Self::handle_rule_error`]).
    #[inline]
    pub fn report_error<P>(&mut self, recognizer: &mut P, e: &ANTLRError)
    where
        P: Parser<'input, 'arena, TF> + ?Sized,
    {
        ErrorStrategy::report_error(self, recognizer.as_dyn_parser_mut(), e)
    }

    /// Calls [`ErrorStrategy::report_match`] (see [`Self::handle_rule_error`]).
    #[inline(always)]
    pub fn report_match<P>(&mut self, recognizer: &mut P)
    where
        P: Parser<'input, 'arena, TF> + ?Sized,
    {
        self.report_match_for(recognizer)
    }
}

impl<'input, 'arena, TF> Drop for ErrorStrategyDelegate<'input, 'arena, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
{
    fn drop(&mut self) {
        if let ErrorStrategyRepr::Custom { data, vtable } = self.repr {
            unsafe {
                drop(Box::from_raw(Self::custom_as_mut_dyn(data, vtable)));
            }
        }
    }
}

impl<'input, 'arena, TF> ErrorStrategy<'input, 'arena, TF>
    for ErrorStrategyDelegate<'input, 'arena, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
{
    #[inline(always)]
    fn reset(&mut self, recognizer: &mut dyn Parser<'input, 'arena, TF>) {
        match &mut self.repr {
            ErrorStrategyRepr::Default(s) => s.reset(recognizer),
            ErrorStrategyRepr::Bail(s) => s.reset(recognizer),
            ErrorStrategyRepr::Custom { data, vtable } => {
                unsafe { Self::custom_as_mut_dyn(*data, *vtable) }.reset(recognizer)
            }
        }
    }

    #[inline(always)]
    fn recover_inline(
        &mut self,
        recognizer: &mut dyn Parser<'input, 'arena, TF>,
        state: i32,
    ) -> Result<&'arena TF::Tok, ANTLRError> {
        match &mut self.repr {
            ErrorStrategyRepr::Default(s) => s.recover_inline(recognizer, state),
            ErrorStrategyRepr::Bail(s) => s.recover_inline(recognizer, state),
            ErrorStrategyRepr::Custom { data, vtable } => {
                unsafe { Self::custom_as_mut_dyn(*data, *vtable) }.recover_inline(recognizer, state)
            }
        }
    }

    #[inline(always)]
    fn recover(
        &mut self,
        recognizer: &mut dyn Parser<'input, 'arena, TF>,
        e: &ANTLRError,
    ) -> Result<(), ANTLRError> {
        match &mut self.repr {
            ErrorStrategyRepr::Default(s) => s.recover(recognizer, e),
            ErrorStrategyRepr::Bail(s) => s.recover(recognizer, e),
            ErrorStrategyRepr::Custom { data, vtable } => {
                unsafe { Self::custom_as_mut_dyn(*data, *vtable) }.recover(recognizer, e)
            }
        }
    }

    #[cold]
    #[inline(never)]
    fn sync(
        &mut self,
        recognizer: &mut dyn Parser<'input, 'arena, TF>,
        state: i32,
    ) -> Result<bool, ANTLRError> {
        match &mut self.repr {
            ErrorStrategyRepr::Default(s) => s.sync(recognizer, state),
            ErrorStrategyRepr::Bail(s) => s.sync(recognizer, state),
            ErrorStrategyRepr::Custom { data, vtable } => {
                unsafe { Self::custom_as_mut_dyn(*data, *vtable) }.sync(recognizer, state)
            }
        }
    }

    #[inline(always)]
    fn in_error_recovery_mode(&mut self, recognizer: &mut dyn Parser<'input, 'arena, TF>) -> bool {
        match &mut self.repr {
            ErrorStrategyRepr::Default(s) => s.error_recovery_mode,
            ErrorStrategyRepr::Bail(s) => s.0.error_recovery_mode,
            ErrorStrategyRepr::Custom { data, vtable } => {
                unsafe { Self::custom_as_mut_dyn(*data, *vtable) }
                    .in_error_recovery_mode(recognizer)
            }
        }
    }

    #[inline(always)]
    fn report_error(&mut self, recognizer: &mut dyn Parser<'input, 'arena, TF>, e: &ANTLRError) {
        match &mut self.repr {
            ErrorStrategyRepr::Default(s) => s.report_error(recognizer, e),
            ErrorStrategyRepr::Bail(s) => s.report_error(recognizer, e),
            ErrorStrategyRepr::Custom { data, vtable } => {
                unsafe { Self::custom_as_mut_dyn(*data, *vtable) }.report_error(recognizer, e)
            }
        }
    }

    #[inline(always)]
    fn report_match(&mut self, recognizer: &mut dyn Parser<'input, 'arena, TF>) {
        match &mut self.repr {
            ErrorStrategyRepr::Default(s) => s.end_error_condition(),
            ErrorStrategyRepr::Bail(_) => {}
            ErrorStrategyRepr::Custom { data, vtable } => {
                unsafe { Self::custom_as_mut_dyn(*data, *vtable) }.report_match(recognizer)
            }
        }
    }

    #[inline(always)]
    fn report_match_for<P>(&mut self, recognizer: &mut P)
    where
        P: Parser<'input, 'arena, TF> + ?Sized,
    {
        match &mut self.repr {
            ErrorStrategyRepr::Default(s) => s.end_error_condition(),
            ErrorStrategyRepr::Bail(_) => {}
            ErrorStrategyRepr::Custom { data, vtable } => {
                Self::report_match_custom(*data, *vtable, recognizer)
            }
        }
    }

    #[inline(always)]
    fn in_error_recovery_mode_for<P>(&mut self, recognizer: &mut P) -> bool
    where
        P: Parser<'input, 'arena, TF> + ?Sized,
    {
        match &mut self.repr {
            ErrorStrategyRepr::Default(s) => s.error_recovery_mode,
            ErrorStrategyRepr::Bail(s) => s.0.error_recovery_mode,
            ErrorStrategyRepr::Custom { data, vtable } => {
                Self::in_error_recovery_mode_custom(*data, *vtable, recognizer)
            }
        }
    }
}

impl<'input, 'arena, TF> ErrorStrategyDelegate<'input, 'arena, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
{
    #[cold]
    #[inline(never)]
    fn report_match_custom<P>(data: *mut (), vtable: *const (), recognizer: &mut P)
    where
        P: Parser<'input, 'arena, TF> + ?Sized,
    {
        unsafe { Self::custom_as_mut_dyn(data, vtable) }
            .report_match(recognizer.as_dyn_parser_mut())
    }

    #[cold]
    #[inline(never)]
    fn in_error_recovery_mode_custom<P>(
        data: *mut (),
        vtable: *const (),
        recognizer: &mut P,
    ) -> bool
    where
        P: Parser<'input, 'arena, TF> + ?Sized,
    {
        unsafe { Self::custom_as_mut_dyn(data, vtable) }
            .in_error_recovery_mode(recognizer.as_dyn_parser_mut())
    }
}

/// Syncs at `state` after the failed prediction `error`, and predicts again
/// with `predict` after each sync that consumed tokens.
///
/// Only a no viable alternative error syncs. The function returns the last
/// prediction error when a sync consumed no tokens.
#[cold]
#[inline(never)]
pub(crate) fn sync_and_predict_again<'input, 'arena, TF, P, E>(
    recognizer: &mut P,
    err_handler: &mut E,
    state: i32,
    mut error: ANTLRError,
    mut predict: impl FnMut(&mut P) -> Result<i32, ANTLRError>,
) -> Result<i32, ANTLRError>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    P: Parser<'input, 'arena, TF>,
    E: ErrorStrategy<'input, 'arena, TF> + ?Sized,
{
    loop {
        if !matches!(error.as_ref(), ANTLRErrorKind::NoAltError(_))
            || !err_handler.sync(recognizer.as_dyn_parser_mut(), state)?
        {
            return Err(error);
        }
        match predict(recognizer) {
            Ok(alt) => return Ok(alt),
            Err(retry_error) => error = retry_error,
        }
    }
}

/// A rule context of the parse tree.
type Ctx<'input, 'arena> = &'arena dyn ParserRuleContext<'input, 'arena>;

/// Returns true if `a` and `b` are the same parse tree node.
fn same_node(a: Ctx<'_, '_>, b: Ctx<'_, '_>) -> bool {
    std::ptr::addr_eq(
        a as *const dyn ParserRuleContext,
        b as *const dyn ParserRuleContext,
    )
}

/// Returns `token`, or `None` if `token` is the placeholder of a missing start
/// or stop token.
fn present_token(token: &dyn Token) -> Option<&dyn Token> {
    (token.get_token_type() != TOKEN_INVALID_TYPE).then_some(token)
}

/// The first `len` children of the rule context `node`.
#[derive(Clone, Copy)]
struct Children<'input, 'arena> {
    node: Ctx<'input, 'arena>,
    len: usize,
}

impl<'input, 'arena> Children<'input, 'arena> {
    fn of(node: Ctx<'input, 'arena>) -> Self {
        Self {
            node,
            len: node.get_child_count(),
        }
    }

    fn is_empty(&self) -> bool {
        self.len == 0
    }

    fn get(&self, index: usize) -> Ctx<'input, 'arena> {
        debug_assert!(index < self.len);
        self.node
            .get_child_ctx(index)
            .expect("child index is in range")
    }

    fn last(&self) -> Option<Ctx<'input, 'arena>> {
        self.len.checked_sub(1).map(|index| self.get(index))
    }
}

/// A subrule that the parse skipped before a failed match: the ATN state
/// before the skipped tokens, and the context of that state.
struct SkippedSubrule<'input, 'arena> {
    state: ATNStateRef,
    ctx: Ctx<'input, 'arena>,
}

/// A part of the parse without tokens in one context: from `start`, the
/// state after a token or a rule call, to `end`.
struct Segment<'input, 'arena> {
    start: ATNStateRef,
    end: ATNStateRef,
    ctx: Ctx<'input, 'arena>,
}

/// Splits the parse from the token at index `last_token` to the state
/// `current` of the context `ctx` into segments, in reverse parse order.
///
/// If an active context on the call stack has not consumed a token yet,
/// this function climbs to its parent context at the invoking state.
fn parse_segments<'input, 'arena>(
    atn: &ATN,
    ctx: Ctx<'input, 'arena>,
    current: ATNStateRef,
    last_token: Option<isize>,
) -> Vec<Segment<'input, 'arena>> {
    enum Step<'input, 'arena> {
        Context {
            ctx: Ctx<'input, 'arena>,
            children: Children<'input, 'arena>,
            end: ATNStateRef,
            is_active: bool,
        },
        Segment(Segment<'input, 'arena>),
    }

    let mut segments = Vec::new();
    let mut stack = vec![Step::Context {
        ctx,
        children: Children::of(ctx),
        end: current,
        is_active: true,
    }];

    while let Some(step) = stack.pop() {
        let (ctx, children, end, is_active) = match step {
            Step::Context {
                ctx,
                children,
                end,
                is_active,
            } => (ctx, children, end, is_active),
            Step::Segment(segment) => {
                if epsilon_reaches(atn, segment.start, segment.end) {
                    segments.push(segment);
                }
                continue;
            }
        };

        let climb = |stack: &mut Vec<Step<'input, 'arena>>| {
            if !is_active {
                return;
            }
            let Some(parent) = ParserRuleContext::get_parent_ctx(ctx) else {
                return;
            };
            let Some((call, _)) = call_states(atn, ctx, parent.get_rule_index()) else {
                return;
            };
            let mut completed = Children::of(parent);
            if completed.last().is_some_and(|last| same_node(last, ctx)) {
                completed.len -= 1;
            }
            stack.push(Step::Context {
                ctx: parent,
                children: completed,
                end: call,
                is_active: true,
            });
        };

        if children.is_empty() {
            let start = atn.rule_to_start_state[ctx.get_rule_index()];
            if epsilon_reaches(atn, start, end) {
                segments.push(Segment { start, end, ctx });
            }
            climb(&mut stack);
            continue;
        }

        let Some(trailing) = trailing_child(children, last_token) else {
            break;
        };
        let mut child = trailing.child;
        if let Some(token) = child.as_terminal_token() {
            if let Some(start) =
                state_after_token(atn, ctx.get_rule_index(), token.get_token_type(), end)
            {
                segments.push(Segment { start, end, ctx });
                break;
            }
            let Some(empty_rule) = trailing.empty_rule_after else {
                break;
            };
            child = empty_rule;
        }
        let Some((call, follow)) = call_states(atn, child, ctx.get_rule_index()) else {
            break;
        };
        if !epsilon_reaches(atn, follow, end) {
            break;
        }
        segments.push(Segment {
            start: follow,
            end,
            ctx,
        });
        if trailing.all_empty {
            // Every completed child of `ctx` matched no tokens. The walk also
            // records the prefix of `ctx` before `call` and climbs if `ctx` is active.
            climb(&mut stack);
            stack.push(Step::Segment(Segment {
                start: atn.rule_to_start_state[ctx.get_rule_index()],
                end: call,
                ctx,
            }));
        }
        stack.push(Step::Context {
            ctx: child,
            children: Children::of(child),
            end: atn.rule_to_stop_state[child.get_rule_index()],
            is_active: false,
        });
    }
    segments
}

/// The first states on the paths without tokens from `from` to `target`
/// whose next tokens do not include `token`.
///
/// Returns `None` when no such state exists, or when two such states have
/// different next tokens.
fn mismatch_frontier(
    atn: &ATN,
    from: ATNStateRef,
    target: ATNStateRef,
    token: i32,
) -> Option<ATNStateRef> {
    let mut frontier: Option<ATNStateRef> = None;
    let mut visited = HashSet::new();
    let mut pending = vec![from];
    while let Some(state) = pending.pop() {
        if !visited.insert(state.get_state_number()) || !epsilon_reaches(atn, state, target) {
            continue;
        }
        let next = atn.next_tokens(&state);
        if !next.contains(token) {
            match frontier {
                None => frontier = Some(state),
                Some(other) if atn.next_tokens(&other) == next => {}
                Some(_) => return None,
            }
            continue;
        }
        if state.get_state_type_id() == ATNSTATE_RULE_STOP {
            continue;
        }
        for transition in state.get_transitions() {
            if let Some(rule_transition) = transition.try_as::<RuleTransition>() {
                if atn
                    .next_tokens(&transition.get_target())
                    .contains(TOKEN_EPSILON)
                {
                    pending.push(rule_transition.follow_state);
                }
            } else if transition.is_epsilon() {
                pending.push(transition.get_target());
            }
        }
    }
    frontier
}

/// The rightmost completed child of a context at `last_token`.
struct TrailingChild<'input, 'arena> {
    child: Ctx<'input, 'arena>,
    /// The rule without tokens after a terminal `child`.
    empty_rule_after: Option<Ctx<'input, 'arena>>,
    /// True when every completed child of the context matched no tokens.
    all_empty: bool,
}

/// Whether the rule context `node` matched no tokens.
fn is_empty_rule(node: Ctx<'_, '_>) -> bool {
    if node.get_child_count() == 0 {
        return true;
    }
    match (present_token(node.start()), present_token(node.stop())) {
        (Some(start), Some(stop)) => start.get_token_index() > stop.get_token_index(),
        (_, None) => true,
        (None, Some(_)) => false,
    }
}

/// Whether the child `node` ends at the token with index `last_token`.
fn ends_at(node: Ctx<'_, '_>, last_token: Option<isize>) -> bool {
    if node.is_error_node() {
        return false;
    }
    let end = match node.as_terminal_token() {
        Some(token) => Some(token.get_token_index()),
        None => present_token(node.stop()).map(|stop| stop.get_token_index()),
    };
    end.is_none_or(|index| index >= 0) && end == last_token
}

/// Finds the child in `children` that consumed the last token, at index
/// `last_token`. The search steps back over trailing rules without tokens.
fn trailing_child<'input, 'arena>(
    children: Children<'input, 'arena>,
    last_token: Option<isize>,
) -> Option<TrailingChild<'input, 'arena>> {
    let mut index = children.len.checked_sub(1)?;
    let mut child = children.get(index);
    if !ends_at(child, last_token) {
        return None;
    }
    while index > 0 && child.as_terminal_token().is_none() && is_empty_rule(child) {
        let previous = children.get(index - 1);
        if !ends_at(previous, last_token) {
            break;
        }
        if previous.as_terminal_token().is_some() {
            return Some(TrailingChild {
                child: previous,
                empty_rule_after: Some(child),
                all_empty: false,
            });
        }
        index -= 1;
        child = previous;
    }
    let all_empty = index == 0 && child.as_terminal_token().is_none() && is_empty_rule(child);
    Some(TrailingChild {
        child,
        empty_rule_after: None,
        all_empty,
    })
}

/// The invoking state and follow state in `parent_rule` of the rule call
/// that created the context `node`.
fn call_states(
    atn: &ATN,
    node: Ctx<'_, '_>,
    parent_rule: usize,
) -> Option<(ATNStateRef, ATNStateRef)> {
    let invoking_state = node.get_invoking_state();
    if invoking_state < 0 {
        return None;
    }
    let call = atn.make_state_ref(invoking_state);
    if call.get_rule_index() as usize != parent_rule {
        return None;
    }
    let transition = call.get_transitions().first()?;
    let rule_transition = transition.try_as::<RuleTransition>()?;
    (transition.get_target().get_rule_index() as usize == node.get_rule_index())
        .then_some((call, rule_transition.follow_state))
}

/// Whether a path without tokens in the rule of `from` leads to `target`.
/// The path can skip a nullable rule call.
fn epsilon_reaches(atn: &ATN, from: ATNStateRef, target: ATNStateRef) -> bool {
    let mut visited = HashSet::new();
    let mut pending = vec![from];
    while let Some(state) = pending.pop() {
        if state == target {
            return true;
        }
        if state.get_state_type_id() == ATNSTATE_RULE_STOP
            || !visited.insert(state.get_state_number())
        {
            continue;
        }
        for transition in state.get_transitions() {
            if let Some(rule_transition) = transition.try_as::<RuleTransition>() {
                if atn
                    .next_tokens(&transition.get_target())
                    .contains(TOKEN_EPSILON)
                {
                    pending.push(rule_transition.follow_state);
                }
            } else if transition.is_epsilon() {
                pending.push(transition.get_target());
            }
        }
    }
    false
}

/// The state after a transition in rule `rule_index` that matches a token
/// of type `token_type`, when that state leads to `target` without tokens.
///
/// Returns `None` when no such state exists, or when two such states have
/// different next tokens.
fn state_after_token(
    atn: &ATN,
    rule_index: usize,
    token_type: i32,
    target: ATNStateRef,
) -> Option<ATNStateRef> {
    let mut found: Option<ATNStateRef> = None;
    let mut visited = HashSet::new();
    let mut pending = vec![atn.rule_to_start_state[rule_index]];
    while let Some(state) = pending.pop() {
        if state.get_state_type_id() == ATNSTATE_RULE_STOP
            || !visited.insert(state.get_state_number())
        {
            continue;
        }
        for transition in state.get_transitions() {
            if let Some(rule_transition) = transition.try_as::<RuleTransition>() {
                pending.push(rule_transition.follow_state);
                continue;
            }
            let next = transition.get_target();
            pending.push(next);
            if transition.is_epsilon()
                || !transition.matches(token_type, TOKEN_MIN_USER_TOKEN_TYPE, atn.max_token_type)
                || !epsilon_reaches(atn, next, target)
            {
                continue;
            }
            match found {
                None => found = Some(next),
                Some(other) if atn.next_tokens(&other) == atn.next_tokens(&next) => {}
                Some(_) => return None,
            }
        }
    }
    found
}
