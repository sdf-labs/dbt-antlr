//! Error reporting
use std::marker::PhantomData;

use bit_set::BitSet;

use crate::atn::atn_config_set::{ATNConfigSet, MutableATNConfigSet};
use crate::dfa::DFA;
use crate::errors::ANTLRError;

use crate::parser::{DynParser, Parser};
use crate::recognizer::Recognizer;

use crate::token::{CommonToken, Token};
use crate::token_factory::TokenFactory;
use std::borrow::Cow;
use std::fmt::Debug;

/// Describes interface for listening on parser/lexer errors.
/// Should only listen for errors, for processing/recovering from errors use `ErrorStrategy`
pub trait ErrorListener<'input, 'arena, R, Tok = CommonToken<'input>>
where
    'input: 'arena,
    R: Recognizer<'input, 'arena, Tok> + ?Sized,
    Tok: Token + 'input,
{
    /// Called when parser/lexer encounter hard error.
    ///
    /// The `_error` is not None for all syntax errors except
    /// when we discover mismatched token errors that we can recover from
    /// in-line, without returning from the surrounding rule (via the single
    /// token insertion and deletion mechanism)
    fn syntax_error(
        &self,
        _recognizer: &R,
        _offending_symbol: Option<&dyn Token>,
        _line: u32,
        _column: i32,
        _msg: &str,
        _error: Option<&ANTLRError>,
    ) {
    }

    #[allow(clippy::too_many_arguments)]
    /// This method is called by the parser when a full-context prediction
    /// results in an ambiguity.
    fn report_ambiguity<'sim>(
        &self,
        _recognizer: &R,
        _dfa: &DFA<'sim, ATNConfigSet<'sim>>,
        _start_index: isize,
        _stop_index: isize,
        _exact: bool,
        _ambig_alts: &BitSet,
        _configs: &MutableATNConfigSet,
    ) {
    }

    /// This method is called when an SLL conflict occurs and the parser is about
    /// to use the full context information to make an LL decision.
    fn report_attempting_full_context<'sim>(
        &self,
        _recognizer: &R,
        _dfa: &DFA<'sim, ATNConfigSet<'sim>>,
        _start_index: isize,
        _stop_index: isize,
        _conflicting_alts: &BitSet,
        _configs: &ATNConfigSet,
    ) {
    }

    /// This method is called by the parser when a full-context prediction has a
    /// unique result.
    fn report_context_sensitivity<'sim>(
        &self,
        _recognizer: &R,
        _dfa: &DFA<'sim, ATNConfigSet<'sim>>,
        _start_index: isize,
        _stop_index: isize,
        _prediction: i32,
        _configs: &MutableATNConfigSet,
    ) {
    }
}

/// Default error listener that outputs errors to stderr
#[derive(Debug)]
pub struct ConsoleErrorListener;

impl<'input, 'arena, R, Tok> ErrorListener<'input, 'arena, R, Tok> for ConsoleErrorListener
where
    'input: 'arena,
    R: Recognizer<'input, 'arena, Tok> + ?Sized,
    Tok: Token + 'input,
{
    fn syntax_error(
        &self,
        _recognizer: &R,
        _offending_symbol: Option<&dyn Token>,
        line: u32,
        column: i32,
        msg: &str,
        _e: Option<&ANTLRError>,
    ) {
        eprintln!("line {}:{} {}", line, column, msg);
    }
}

/// This implementation of `ErrorListener` can be used to identify
/// certain potential correctness and performance problems in grammars. "Reports"
/// are made by calling `Parser::notify_error_listeners` with the appropriate
/// message.
///
/// - Ambiguities: These are cases where more than one path through the grammar
///   can match the input.
/// - Weak context sensitivity</b>: These are cases where full-context
///   prediction resolved an SLL conflict to a unique alternative which equaled
///   the minimum alternative of the SLL conflict.
/// - Strong (forced) context sensitivity: These are cases where the
///   full-context prediction resolved an SLL conflict to a unique alternative,
///   *and* the minimum alternative of the SLL conflict was found to not be a
///   truly viable alternative. Two-stage parsing cannot be used for inputs
///   where this situation occurs.
#[derive(Debug)]
pub struct DiagnosticErrorListener<'input, 'arena, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
{
    exact_only: bool,
    pd: PhantomData<fn() -> (&'arena TF, &'input str)>,
}

impl<'input, 'arena, TF> DiagnosticErrorListener<'input, 'arena, TF>
where
    TF: TokenFactory<'input, 'arena> + 'arena,
{
    /// When `exact_only` is true, only exactly known ambiguities are reported.
    pub fn new(exact_only: bool) -> Self {
        Self {
            exact_only,
            pd: PhantomData,
        }
    }

    fn get_decision_description<'sim, R>(
        &self,
        recog: &R,
        dfa: &DFA<'sim, ATNConfigSet<'sim>>,
    ) -> String
    where
        'input: 'arena,
        R: Recognizer<'input, 'arena, TF::Tok> + ?Sized,
    {
        let decision = dfa.decision;
        let rule_index = dfa.atn_start_state.get_rule_index();

        let rule_names = recog.get_rule_names();
        if let Some(&rule_name) = rule_names.get(rule_index as usize) {
            format!("{} ({})", decision, rule_name)
        } else {
            decision.to_string()
        }
    }
    /// Computes the set of conflicting or ambiguous alternatives from a
    /// configuration set, if that information was not already provided by the
    /// parser in `alts`.
    pub fn get_conflicting_alts<'a, 'sim>(
        &self,
        alts: Option<&'a BitSet>,
        _configs: &ATNConfigSet<'sim>,
    ) -> Cow<'a, BitSet> {
        match alts {
            Some(alts) => Cow::Borrowed(alts),
            None => Cow::Owned(
                _configs
                    .get_items()
                    .map(|config| config.get_alt() as usize)
                    .collect::<BitSet>(),
            ),
        }
    }
}

impl<'input, 'arena, TF, P> ErrorListener<'input, 'arena, P, TF::Tok>
    for DiagnosticErrorListener<'input, 'arena, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    P: Parser<'input, 'arena, TF> + ?Sized,
{
    fn report_ambiguity<'sim>(
        &self,
        recognizer: &P,
        dfa: &DFA<'sim, ATNConfigSet<'sim>>,
        start_index: isize,
        stop_index: isize,
        exact: bool,
        ambig_alts: &BitSet<u32>,
        _configs: &MutableATNConfigSet,
    ) {
        if self.exact_only && !exact {
            return;
        }
        let msg = format!(
            "reportAmbiguity d={}: ambigAlts={:?}, input='{}'",
            self.get_decision_description(recognizer, dfa),
            ambig_alts,
            recognizer
                .get_input_stream()
                .get_text_from_interval(start_index, stop_index)
        );
        recognizer.notify_error_listeners(msg, None, None);
    }

    fn report_attempting_full_context<'sim>(
        &self,
        recognizer: &P,
        dfa: &DFA<'sim, ATNConfigSet<'sim>>,
        start_index: isize,
        stop_index: isize,
        _conflicting_alts: &BitSet<u32>,
        _configs: &ATNConfigSet,
    ) {
        let msg = format!(
            "reportAttemptingFullContext d={}, input='{}'",
            self.get_decision_description(recognizer, dfa),
            recognizer
                .get_input_stream()
                .get_text_from_interval(start_index, stop_index)
        );
        recognizer.notify_error_listeners(msg, None, None);
    }

    fn report_context_sensitivity<'sim>(
        &self,
        recognizer: &P,
        dfa: &DFA<'sim, ATNConfigSet<'sim>>,
        start_index: isize,
        stop_index: isize,
        _prediction: i32,
        _configs: &MutableATNConfigSet,
    ) {
        let msg = format!(
            "reportContextSensitivity d={}, input='{}'",
            self.get_decision_description(recognizer, dfa),
            recognizer
                .get_input_stream()
                .get_text_from_interval(start_index, stop_index)
        );
        recognizer.notify_error_listeners(msg, None, None);
    }
}

/// The type of the error listeners of a parser.
type ParserErrorListener<'input, 'arena, TF> = dyn ErrorListener<
        'input,
        'arena,
        DynParser<'input, 'arena, TF>,
        <TF as TokenFactory<'input, 'arena>>::Tok,
    > + 'input;

/// A replacement for `Box<ParserErrorListener>` with covariant parameters.
///
/// `Box<dyn Trait>` is invariant over the type parameters of the trait. This
/// type is covariant over `'input` and `TF`, so a parser that holds it stays
/// covariant too.
struct ErrorListenerDelegate<'input, 'arena, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
{
    data: *mut (),
    vtable: *const (),

    // Invariant over 'arena, covariant over 'input, TF
    _marker: PhantomData<(&'input (), *mut &'arena (), TF)>,
}

impl<'input, 'arena, TF> ErrorListenerDelegate<'input, 'arena, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
{
    fn new(inner: Box<ParserErrorListener<'input, 'arena, TF>>) -> Self {
        let raw = Box::into_raw(inner);
        // SAFETY: *mut dyn Trait is a fat pointer (data_ptr, vtable_ptr).
        let (data, vtable): (*mut (), *const ()) = unsafe { std::mem::transmute(raw) };
        Self {
            data,
            vtable,
            _marker: PhantomData,
        }
    }

    #[inline(always)]
    fn as_dyn(&self) -> &ParserErrorListener<'input, 'arena, TF> {
        // SAFETY: `data` and `vtable` come from a `Box<ParserErrorListener>`.
        // The [ErrorListener] trait is covariant over 'input.
        unsafe { std::mem::transmute((self.data as *const (), self.vtable)) }
    }
}

impl<'input, 'arena, TF> Drop for ErrorListenerDelegate<'input, 'arena, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
{
    fn drop(&mut self) {
        unsafe {
            let ptr: *mut ParserErrorListener<'input, 'arena, TF> =
                std::mem::transmute((self.data, self.vtable));
            drop(Box::from_raw(ptr));
        }
    }
}

/// The error listeners of a parser.
///
/// The listeners get the parser as a `dyn Parser`. Thus all parsers share one
/// copy of the code that calls the listeners.
pub(crate) struct ErrorListenerSet<'input, 'arena, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
{
    has_default_console_listener: bool,
    primary: Option<ErrorListenerDelegate<'input, 'arena, TF>>,
    others: Vec<ErrorListenerDelegate<'input, 'arena, TF>>,
}

impl<'input, 'arena, TF> ErrorListenerSet<'input, 'arena, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
{
    /// Creates a set that contains only the console listener.
    pub(crate) fn new() -> Self {
        Self {
            has_default_console_listener: true,
            primary: None,
            others: Vec::new(),
        }
    }

    pub(crate) fn add(&mut self, listener: Box<ParserErrorListener<'input, 'arena, TF>>) {
        let delegate = ErrorListenerDelegate::new(listener);
        if self.primary.is_none() {
            self.primary = Some(delegate);
        } else {
            self.others.push(delegate);
        }
    }

    /// Removes all listeners, the console listener included.
    pub(crate) fn clear(&mut self) {
        self.has_default_console_listener = false;
        self.primary = None;
        self.others.clear();
    }

    /// Returns true if no listener gets syntax errors.
    #[inline]
    pub(crate) fn is_empty(&self) -> bool {
        !self.has_default_console_listener && self.primary.is_none() && self.others.is_empty()
    }

    fn listeners(&self) -> impl Iterator<Item = &ParserErrorListener<'input, 'arena, TF>> {
        self.primary
            .iter()
            .chain(self.others.iter())
            .map(ErrorListenerDelegate::as_dyn)
    }

    /// Sends a syntax error to all listeners.
    ///
    /// If `offending_token` is `None`, the current token is the offending
    /// token.
    #[inline(never)]
    pub(crate) fn notify(
        &self,
        recognizer: &DynParser<'input, 'arena, TF>,
        msg: String,
        offending_token: Option<isize>,
        err: Option<&ANTLRError>,
    ) {
        if self.is_empty() {
            return;
        }
        let offending_token: &dyn Token = match offending_token {
            None => recognizer.get_current_token(),
            Some(index) => recognizer.get_input_stream().get(index),
        };
        let line = offending_token.get_line();
        let column = offending_token.get_char_position_in_line();

        if self.has_default_console_listener {
            ConsoleErrorListener.syntax_error(
                recognizer,
                Some(offending_token),
                line,
                column,
                &msg,
                err,
            );
        }
        for listener in self.listeners() {
            listener.syntax_error(recognizer, Some(offending_token), line, column, &msg, err);
        }
    }

    #[allow(clippy::too_many_arguments)]
    #[inline(never)]
    pub(crate) fn report_ambiguity<'sim>(
        &self,
        recognizer: &DynParser<'input, 'arena, TF>,
        dfa: &DFA<'sim, ATNConfigSet<'sim>>,
        start_index: isize,
        stop_index: isize,
        exact: bool,
        ambig_alts: &BitSet,
        configs: &MutableATNConfigSet,
    ) {
        for listener in self.listeners() {
            listener.report_ambiguity(
                recognizer,
                dfa,
                start_index,
                stop_index,
                exact,
                ambig_alts,
                configs,
            );
        }
    }

    #[inline(never)]
    pub(crate) fn report_attempting_full_context<'sim>(
        &self,
        recognizer: &DynParser<'input, 'arena, TF>,
        dfa: &DFA<'sim, ATNConfigSet<'sim>>,
        start_index: isize,
        stop_index: isize,
        conflicting_alts: &BitSet,
        configs: &ATNConfigSet,
    ) {
        for listener in self.listeners() {
            listener.report_attempting_full_context(
                recognizer,
                dfa,
                start_index,
                stop_index,
                conflicting_alts,
                configs,
            );
        }
    }

    #[inline(never)]
    pub(crate) fn report_context_sensitivity<'sim>(
        &self,
        recognizer: &DynParser<'input, 'arena, TF>,
        dfa: &DFA<'sim, ATNConfigSet<'sim>>,
        start_index: isize,
        stop_index: isize,
        prediction: i32,
        configs: &MutableATNConfigSet,
    ) {
        for listener in self.listeners() {
            listener.report_context_sensitivity(
                recognizer,
                dfa,
                start_index,
                stop_index,
                prediction,
                configs,
            );
        }
    }
}

/*
impl DefaultErrorListener {
    fn new_default_error_listener() -> * DefaultErrorListener { unimplemented!() }

    fn syntax_error(&self, recognizer: Recognizer, offendingSymbol: interface {
    }, line: isize, column: isize, msg: String, e: RecognitionError) { unimplemented!() }

    fn report_ambiguity(&self, recognizer: Parser, dfa: * DFA, startIndex: isize, stopIndex: isize, exact: bool, ambigAlts: * BitSet, configs: ATNConfigSet) { unimplemented!() }

    fn report_attempting_full_context(&self, recognizer: Parser, dfa: * DFA, startIndex: isize, stopIndex: isize, conflictingAlts: * BitSet, configs: ATNConfigSet) { unimplemented!() }

    fn report_context_sensitivity(&self, recognizer: Parser, dfa: * DFA, startIndex: isize, stopIndex: isize, prediction: isize, configs: ATNConfigSet) { unimplemented!() }

    pub struct ConsoleErrorListener {
    base: DefaultErrorListener,
    }

    fn new_console_error_listener() -> * ConsoleErrorListener { unimplemented!() }

    var ConsoleErrorListenerINSTANCE = NewConsoleErrorListener()

    fn syntax_error(&self, recognizer: Recognizer, offendingSymbol: interface {
    }, line: isize, column: isize, msg: String, e: RecognitionError) {
        fmt.Fprintln(os.Stderr, "line " + strconv.Itoa(line) + ":" + strconv.Itoa(column) + " " + msg)
    }

    pub struct ProxyErrorListener {
    base: DefaultErrorListener,
    delegates: Vec < ErrorListener > ,
    }

    fn new_proxy_error_listener(delegates Vec<ErrorListener>) -> * ProxyErrorListener { unimplemented!() }

    fn syntax_error(&self, recognizer: Recognizer, offendingSymbol: interface {
    }, line: isize, column: isize, msg: String, e: RecognitionError) {
        for _, d: = range p.delegates {
            d.SyntaxError(recognizer, offendingSymbol, line, column, msg, e)
        }
    }

    fn report_ambiguity(&self, recognizer: Parser, dfa: * DFA, startIndex: isize, stopIndex: isize, exact: bool, ambigAlts: * BitSet, configs: ATNConfigSet) { unimplemented!() }

    fn report_attempting_full_context(&self, recognizer: Parser, dfa: * DFA, startIndex: isize, stopIndex: isize, conflictingAlts: * BitSet, configs: ATNConfigSet) { unimplemented!() }

    fn report_context_sensitivity(&self, recognizer: Parser, dfa: * DFA, startIndex: isize, stopIndex: isize, prediction: isize, configs: ATNConfigSet) { unimplemented!() }
}
 */
