// Generated from LoopSibling.g4 by dbt-antlr 0.17
use dbt_antlr_runtime::prelude::*;
use dbt_antlr_runtime::atn::ParserATNSimulatorManager as ATNSimulatorManager;
dbt_antlr_runtime::check_version!("0","17");
pub const LoopSibling_T__0:i32=1; 
pub const LoopSibling_T__1:i32=2; 
pub const LoopSibling_T__2:i32=3; 
pub const LoopSibling_T__3:i32=4; 
pub const LoopSibling_T__4:i32=5; 
pub const LoopSibling_T__5:i32=6; 
pub const LoopSibling_T__6:i32=7; 
pub const LoopSibling_T__7:i32=8; 
pub const LoopSibling_T__8:i32=9; 
pub const LoopSibling_T__9:i32=10; 
pub const LoopSibling_T__10:i32=11; 
pub const LoopSibling_T__11:i32=12; 
pub const LoopSibling_ID:i32=13; 
pub const LoopSibling_WS:i32=14;
pub const LoopSibling_EOF:i32=EOF;
pub const RULE_start:usize = 0; 
pub const RULE_expr:usize = 1; 
pub const RULE_term:usize = 2; 
pub const RULE_cond:usize = 3; 
pub const RULE_tail:usize = 4; 
pub const RULE_prec:usize = 5;
pub const ruleNames: [&'static str; 6] = [
    "start", "expr", "term", "cond", "tail", "prec"
];

pub const _LITERAL_NAMES: [Option<&'static str>;13] = [
	None, Some("';'"), Some("'-'"), Some("'with'"), Some("'if'"), Some("'opt'"), 
	Some("'prec'"), Some("'!'"), Some("'pair'"), Some("'?'"), Some("'+'"), 
	Some("'*'"), Some("':'")
];
pub const _SYMBOLIC_NAMES: [Option<&'static str>;15]  = [
	None, None, None, None, None, None, None, None, None, None, None, None, 
	None, Some("ID"), Some("WS")
];

static VOCABULARY: LazyLock<Box<dyn Vocabulary>> = LazyLock::new(|| Box::new(VocabularyImpl::new(_LITERAL_NAMES.iter(), _SYMBOLIC_NAMES.iter(), None)));

pub type BaseParserType<'input, 'arena, Input, TF> = BaseParser<'input, 'arena, LoopSiblingParserExt<'input, 'arena>, LoopSiblingParserNodeKind, Input, TF>;
pub fn parser_simulator_manager() -> &'static ATNSimulatorManager { &ATN_SIMULATOR_MANAGER }

pub struct LoopSiblingParser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
	base: BaseParserType<'input, 'arena, Input, TF>,
    err_handler: ErrorStrategyDelegate<'input, 'arena, TF, BaseParserType<'input, 'arena, Input, TF>>,
}

impl<'input, 'arena, Input, TF> LoopSiblingParser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    fn with_delegate(arena: &'arena Arena, input: Input, err_handler: ErrorStrategyDelegate<'input, 'arena, TF, BaseParserType<'input, 'arena, Input, TF>>) -> Self {
		Self {
			base: BaseParser::new_base_parser(
				arena, input,
				LoopSiblingParserExt {
					_pd: Default::default(),
				}
			),
            err_handler,
        }
    }

    pub fn with_strategy(arena: &'arena Arena, input: Input, strategy: Box<dyn ErrorStrategy<'input, 'arena, TF, BaseParserType<'input, 'arena, Input, TF>> + 'arena>) -> Self {
        Self::with_delegate(arena, input, unsafe { ErrorStrategyDelegate::new(strategy) })
    }

    pub fn new(arena: &'arena Arena, input: Input) -> Self {
        Self::with_delegate(arena, input, ErrorStrategyDelegate::new_default())
    }

    pub fn set_error_strategy(&mut self, strategy: Box<dyn ErrorStrategy<'input, 'arena, TF, BaseParserType<'input, 'arena, Input, TF>> + 'arena>) {
        self.err_handler = unsafe { ErrorStrategyDelegate::new(strategy) };
    }

    /// Adds parse listener for this parser
    /// returns `listener_id` that can be used later to get listener back
    ///
    /// ### Example for listener usage:
    /// todo
    pub fn add_parse_listener<L>(
        &mut self,
        listener: Box<L>,
    ) -> ListenerId<L>
    where
        L: ParseTreeListener<'arena, LoopSiblingParserNodeKind, TF::Tok> + 'static,
    {
        let id = ListenerId::new(&listener);
        self.base.add_dyn_parse_listener(listener);
        id
    }
}
pub struct LoopSiblingTreeWalker;
impl LoopSiblingTreeWalker
{
    pub fn walk<'input, 'arena, Tok, L, T>(
        listener: Box<L>,
        tree: &'arena T,
    ) -> Result<Box<L>, ANTLRError>
    where
        'input: 'arena,
        L: ParseTreeListener<'arena, LoopSiblingParserNodeKind, Tok> + 'static,
        T: NodeInner<'input, 'arena, LoopSiblingParserNodeKind, Tok>,
        Tok: Token + 'input,
    {
        let listener_ptr = Box::into_raw(listener);
        let listener = unsafe { Box::from_raw(listener_ptr as *mut <LoopSiblingParserNodeKind as NodeKindType<Tok>>::Listener) };
        let listener = ParseTreeWalker::walk(listener, tree.as_node())?;
        Ok(unsafe { Box::from_raw(Box::into_raw(listener) as *mut L) } )
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u16)]
pub enum LoopSiblingParserNodeKind {
    Error = 0,
    Terminal = 1,
    StartContext = 2,
    ExprContext = 3,
    TermContext = 4,
    CondContext = 5,
    TailContext = 6,
    PrecContext = 7,
}
pub type LoopSiblingParserNode<'input, 'arena, Tok = CommonToken<'input>> = TreeNode<'input, 'arena, LoopSiblingParserNodeKind, Tok>;

dbt_antlr_runtime::impl_deref! { parser => LoopSiblingParser }
dbt_antlr_runtime::impl_node_kind! { LoopSiblingParserNodeKind {
; StartContext(), ExprContext(), TermContext(), CondContext(), TailContext(), PrecContext(), 
    }; 
}

pub struct LoopSiblingParserExt<'input, 'arena> {
	_pd: PhantomData<(&'input str, &'arena ())>,
}

impl<'input, 'arena> LoopSiblingParserExt<'input, 'arena> {
}

dbt_antlr_runtime::impl_parser_recog! { LoopSiblingParserExt, LoopSiblingParserNodeKind, "LoopSibling.g4"; sempred (LoopSiblingParserNode<'input, 'arena, TF::Tok>, LoopSiblingParser) { 1 => expr_sempred,
2 => term_sempred,
3 => cond_sempred,
4 => tail_sempred,
5 => prec_sempred, } }

impl<'input, 'arena, Input, TF> LoopSiblingParser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
	fn expr_sempred(_ctx: Option<&'arena ExprContext<'input, 'arena, TF::Tok>>, pred_index:i32, recog: &mut <Self as Deref>::Target) -> bool
	 {
		match pred_index {
	        0 => {
			recog.precpred(None, 4)
		    }
	        1 => {
			recog.precpred(None, 3)
		    }
		    _ => true
		}
	}

	fn term_sempred(_ctx: Option<&'arena TermContext<'input, 'arena, TF::Tok>>, pred_index:i32, recog: &mut <Self as Deref>::Target) -> bool
	 {
		match pred_index {
	        2 => {
			recog.precpred(None, 4)
		    }
		    _ => true
		}
	}

	fn cond_sempred(_ctx: Option<&'arena CondContext<'input, 'arena, TF::Tok>>, pred_index:i32, recog: &mut <Self as Deref>::Target) -> bool
	 {
		match pred_index {
	        3 => {
			recog.precpred(None, 4)
		    }
	        4 => {
			recog.precpred(None, 3)
		    }
		    _ => true
		}
	}

	fn tail_sempred(_ctx: Option<&'arena TailContext<'input, 'arena, TF::Tok>>, pred_index:i32, recog: &mut <Self as Deref>::Target) -> bool
	 {
		match pred_index {
	        5 => {
			recog.precpred(None, 4)
		    }
	        6 => {
			recog.precpred(None, 3)
		    }
		    _ => true
		}
	}

	fn prec_sempred(_ctx: Option<&'arena PrecContext<'input, 'arena, TF::Tok>>, pred_index:i32, recog: &mut <Self as Deref>::Target) -> bool
	 {
		match pred_index {
	        7 => {
			recog.precpred(None, 4)
		    }
	        8 => {
			recog.precpred(None, 3)
		    }
	        9 => {
			recog.precpred(None, 2)
		    }
		    _ => true
		}
	}
}
//------------------- start ----------------
pub type StartContextAll<'input, 'arena, Tok = CommonToken<'input>> = StartContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { LoopSiblingParserNodeKind, StartContext, StartContextExt, RULE_start }

pub trait StartContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    fn expr_all(&self) -> Vec<&'arena ExprContextAll<'input, 'arena, Tok>>;
    fn expr(&self, i: usize) -> Option<&'arena ExprContextAll<'input, 'arena, Tok>>;
    /// Retrieves first TerminalNode corresponding to token EOF
    /// Returns `None` if there is no child corresponding to token EOF
    fn EOF(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    fn term(&self) -> Option<&'arena TermContextAll<'input, 'arena, Tok>>;
    fn cond(&self) -> Option<&'arena CondContextAll<'input, 'arena, Tok>>;
    fn tail(&self) -> Option<&'arena TailContextAll<'input, 'arena, Tok>>;
    fn prec(&self) -> Option<&'arena PrecContextAll<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> StartContextAttrs<'input, 'arena, Tok> for StartContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    fn expr_all(&self) -> Vec<&'arena ExprContextAll<'input, 'arena, Tok>> {
        self.children_of_type().collect()
    }
    fn expr(&self, i: usize) -> Option<&'arena ExprContextAll<'input, 'arena, Tok>> {
        self.child_of_type(i)
    }
    /// Retrieves first TerminalNode corresponding to token EOF
    /// Returns `None` if there is no child corresponding to token EOF
    fn EOF(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(LoopSibling_EOF, 0)
    }
    fn term(&self) -> Option<&'arena TermContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    fn cond(&self) -> Option<&'arena CondContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    fn tail(&self) -> Option<&'arena TailContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    fn prec(&self) -> Option<&'arena PrecContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
}

impl<'input, 'arena, Input, TF> LoopSiblingParser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn start(&mut self,) -> Result<&'arena StartContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._start(-1)
	}

	fn _start(&mut self, _invoking_state: i32) -> Result<&'arena StartContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| StartContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena StartContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		match { let _sdp = recog.base.dfa_predict_sync(0, 39, &mut recog.err_handler)?; if _sdp == INVALID_ALT { recog.base.adaptive_predict_sync(0, 39, &mut recog.err_handler)? } else { _sdp } } {
			1 =>{
				/*------- Outer Most Alt 1 -------*/
				{
				recog.expr_rec(0, 12)?;
				recog.expr_rec(0, 13)?;
				recog.base.match_token(LoopSibling_T__0, 14, &mut recog.err_handler)?;
				recog.base.match_token(LoopSibling_EOF, 15, &mut recog.err_handler)?;
				}
			}
		,
			2 =>{
				/*------- Outer Most Alt 2 -------*/
				{
				recog.expr_rec(0, 17)?;
				recog.base.match_token(LoopSibling_T__1, 18, &mut recog.err_handler)?;
				recog.base.match_token(LoopSibling_T__1, 19, &mut recog.err_handler)?;
				recog.base.match_token(LoopSibling_T__0, 20, &mut recog.err_handler)?;
				recog.base.match_token(LoopSibling_EOF, 21, &mut recog.err_handler)?;
				}
			}
		,
			3 =>{
				/*------- Outer Most Alt 3 -------*/
				{
				recog.base.match_token(LoopSibling_T__2, 23, &mut recog.err_handler)?;
				recog.term_rec(0, 24)?;
				recog.base.match_token(LoopSibling_EOF, 25, &mut recog.err_handler)?;
				}
			}
		,
			4 =>{
				/*------- Outer Most Alt 4 -------*/
				{
				recog.base.match_token(LoopSibling_T__3, 27, &mut recog.err_handler)?;
				recog.cond_rec(0, 28)?;
				recog.base.match_token(LoopSibling_EOF, 29, &mut recog.err_handler)?;
				}
			}
		,
			5 =>{
				/*------- Outer Most Alt 5 -------*/
				{
				recog.base.match_token(LoopSibling_T__4, 31, &mut recog.err_handler)?;
				recog.tail_rec(0, 32)?;
				recog.base.match_token(LoopSibling_EOF, 33, &mut recog.err_handler)?;
				}
			}
		,
			6 =>{
				/*------- Outer Most Alt 6 -------*/
				{
				recog.base.match_token(LoopSibling_T__5, 35, &mut recog.err_handler)?;
				recog.prec_rec(0, 36)?;
				recog.base.match_token(LoopSibling_EOF, 37, &mut recog.err_handler)?;
				}
			}

			_ => {}
		}
		})
	}
}
//------------------- expr ----------------
pub type ExprContextAll<'input, 'arena, Tok = CommonToken<'input>> = ExprContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { LoopSiblingParserNodeKind, ExprContext, ExprContextExt, RULE_expr }

pub trait ExprContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    fn expr_all(&self) -> Vec<&'arena ExprContextAll<'input, 'arena, Tok>>;
    fn expr(&self, i: usize) -> Option<&'arena ExprContextAll<'input, 'arena, Tok>>;
    /// Retrieves first TerminalNode corresponding to token ID
    /// Returns `None` if there is no child corresponding to token ID
    fn ID(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> ExprContextAttrs<'input, 'arena, Tok> for ExprContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    fn expr_all(&self) -> Vec<&'arena ExprContextAll<'input, 'arena, Tok>> {
        self.children_of_type().collect()
    }
    fn expr(&self, i: usize) -> Option<&'arena ExprContextAll<'input, 'arena, Tok>> {
        self.child_of_type(i)
    }
    /// Retrieves first TerminalNode corresponding to token ID
    /// Returns `None` if there is no child corresponding to token ID
    fn ID(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(LoopSibling_ID, 0)
    }
}

impl<'input, 'arena, Input, TF> LoopSiblingParser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn  expr(&mut self,) -> Result<&'arena ExprContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self.expr_rec(0, -1)
	}

	fn expr_rec(&mut self, _p: i32, _parentState: i32) -> Result<&'arena ExprContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::check_thread_stack!(self.expr_rec(_p, _parentState));
        dbt_antlr_runtime::parse_rule!(rec recog = self, _parentctx, |_parentctx| ExprContextExt::create(recog.get_arena(), _parentctx, _parentState); _p; {
        let _local_ctx_fn = |recog: &Self| -> &'arena ExprContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let _startState = 2;
        let mut _alt: i32;
		/*------- Outer Most Alt 1 -------*/
		{
		loop {
		match recog.base.input.la(1) {
		    LoopSibling_T__1  => {
		        {
		        recog.base.match_token(LoopSibling_T__1, 42, &mut recog.err_handler)?;
		        recog.expr_rec(2, 43)?;
		        }}
		    LoopSibling_ID  => {
		        {
		        recog.base.match_token(LoopSibling_ID, 44, &mut recog.err_handler)?;
		        }}
			_ => {
				recog.base.sync_or_no_alt(45, &mut recog.err_handler)?;
				continue
			}
		}
		break
		}
		let tmp = recog.input.lt(-1);
		recog.base.with_mut_ctx(|ctx| { ctx.set_stop(tmp.map(|t| t as _)); });
		_alt = { let _sdp = recog.base.dfa_predict(3, 54)?; if _sdp == INVALID_ALT { recog.get_interpreter().adaptive_predict(3, 54, &mut recog.base)? } else { _sdp } };
		while { _alt!=2 && _alt!=INVALID_ALT } {
			if _alt==1 {
				recog.trigger_exit_rule_event()?;
				{
				match { let _sdp = recog.base.dfa_predict_sync(2, 52, &mut recog.err_handler)?; _sdp } {
					1 =>{
						{
						/*recRuleAltStartAction*/
						let tmp = ExprContextExt::create(recog.get_arena(), _parentctx, _parentState)?;
						let _prevctx = recog.push_new_recursion_context(tmp.into(), _startState)?;

						if !({recog.precpred(None, 4)}) {
							Err(ANTLRError::failed_predicate(&mut recog.base, 47, Some("recog.precpred(None, 4)".to_owned()), None))?;
						}
						recog.base.match_token(LoopSibling_T__1, 48, &mut recog.err_handler)?;
						recog.expr_rec(5, 49)?;
						}
					}
				,
					2 =>{
						{
						/*recRuleAltStartAction*/
						let tmp = ExprContextExt::create(recog.get_arena(), _parentctx, _parentState)?;
						let _prevctx = recog.push_new_recursion_context(tmp.into(), _startState)?;

						if !({recog.precpred(None, 3)}) {
							Err(ANTLRError::failed_predicate(&mut recog.base, 50, Some("recog.precpred(None, 3)".to_owned()), None))?;
						}
						recog.base.match_token(LoopSibling_T__6, 51, &mut recog.err_handler)?;
						}
					}

					_ => {}
				}
				} 
			}
			_alt = { let _sdp = recog.base.dfa_predict(3, 56)?; if _sdp == INVALID_ALT { recog.get_interpreter().adaptive_predict(3, 56, &mut recog.base)? } else { _sdp } };
		}
		}
		})
	}
}
//------------------- term ----------------
pub type TermContextAll<'input, 'arena, Tok = CommonToken<'input>> = TermContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { LoopSiblingParserNodeKind, TermContext, TermContextExt, RULE_term }

pub trait TermContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    fn term_all(&self) -> Vec<&'arena TermContextAll<'input, 'arena, Tok>>;
    fn term(&self, i: usize) -> Option<&'arena TermContextAll<'input, 'arena, Tok>>;
    /// Retrieves first TerminalNode corresponding to token ID
    /// Returns `None` if there is no child corresponding to token ID
    fn ID(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> TermContextAttrs<'input, 'arena, Tok> for TermContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    fn term_all(&self) -> Vec<&'arena TermContextAll<'input, 'arena, Tok>> {
        self.children_of_type().collect()
    }
    fn term(&self, i: usize) -> Option<&'arena TermContextAll<'input, 'arena, Tok>> {
        self.child_of_type(i)
    }
    /// Retrieves first TerminalNode corresponding to token ID
    /// Returns `None` if there is no child corresponding to token ID
    fn ID(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(LoopSibling_ID, 0)
    }
}

impl<'input, 'arena, Input, TF> LoopSiblingParser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn  term(&mut self,) -> Result<&'arena TermContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self.term_rec(0, -1)
	}

	fn term_rec(&mut self, _p: i32, _parentState: i32) -> Result<&'arena TermContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::check_thread_stack!(self.term_rec(_p, _parentState));
        dbt_antlr_runtime::parse_rule!(rec recog = self, _parentctx, |_parentctx| TermContextExt::create(recog.get_arena(), _parentctx, _parentState); _p; {
        let _local_ctx_fn = |recog: &Self| -> &'arena TermContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let _startState = 4;
        let mut _alt: i32;
		/*------- Outer Most Alt 1 -------*/
		{
		loop {
		match recog.base.input.la(1) {
		    LoopSibling_T__7  => {
		        {
		        recog.base.match_token(LoopSibling_T__7, 58, &mut recog.err_handler)?;
		        recog.term_rec(0, 59)?;
		        recog.term_rec(3, 60)?;
		        }}
		    LoopSibling_T__1  => {
		        {
		        recog.base.match_token(LoopSibling_T__1, 62, &mut recog.err_handler)?;
		        recog.term_rec(2, 63)?;
		        }}
		    LoopSibling_ID  => {
		        {
		        recog.base.match_token(LoopSibling_ID, 64, &mut recog.err_handler)?;
		        }}
			_ => {
				recog.base.sync_or_no_alt(65, &mut recog.err_handler)?;
				continue
			}
		}
		break
		}
		let tmp = recog.input.lt(-1);
		recog.base.with_mut_ctx(|ctx| { ctx.set_stop(tmp.map(|t| t as _)); });
		_alt = { let _sdp = recog.base.dfa_predict(5, 72)?; if _sdp == INVALID_ALT { recog.get_interpreter().adaptive_predict(5, 72, &mut recog.base)? } else { _sdp } };
		while { _alt!=2 && _alt!=INVALID_ALT } {
			if _alt==1 {
				recog.trigger_exit_rule_event()?;
				{
				{
				/*recRuleAltStartAction*/
				let tmp = TermContextExt::create(recog.get_arena(), _parentctx, _parentState)?;
				let _prevctx = recog.push_new_recursion_context(tmp.into(), _startState)?;

				if !({recog.precpred(None, 4)}) {
					Err(ANTLRError::failed_predicate(&mut recog.base, 67, Some("recog.precpred(None, 4)".to_owned()), None))?;
				}
				recog.base.match_token(LoopSibling_T__1, 68, &mut recog.err_handler)?;
				recog.term_rec(5, 69)?;
				}
				} 
			}
			_alt = { let _sdp = recog.base.dfa_predict(5, 74)?; if _sdp == INVALID_ALT { recog.get_interpreter().adaptive_predict(5, 74, &mut recog.base)? } else { _sdp } };
		}
		}
		})
	}
}
//------------------- cond ----------------
pub type CondContextAll<'input, 'arena, Tok = CommonToken<'input>> = CondContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { LoopSiblingParserNodeKind, CondContext, CondContextExt, RULE_cond }

pub trait CondContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    fn cond_all(&self) -> Vec<&'arena CondContextAll<'input, 'arena, Tok>>;
    fn cond(&self, i: usize) -> Option<&'arena CondContextAll<'input, 'arena, Tok>>;
    /// Retrieves first TerminalNode corresponding to token ID
    /// Returns `None` if there is no child corresponding to token ID
    fn ID(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> CondContextAttrs<'input, 'arena, Tok> for CondContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    fn cond_all(&self) -> Vec<&'arena CondContextAll<'input, 'arena, Tok>> {
        self.children_of_type().collect()
    }
    fn cond(&self, i: usize) -> Option<&'arena CondContextAll<'input, 'arena, Tok>> {
        self.child_of_type(i)
    }
    /// Retrieves first TerminalNode corresponding to token ID
    /// Returns `None` if there is no child corresponding to token ID
    fn ID(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(LoopSibling_ID, 0)
    }
}

impl<'input, 'arena, Input, TF> LoopSiblingParser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn  cond(&mut self,) -> Result<&'arena CondContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self.cond_rec(0, -1)
	}

	fn cond_rec(&mut self, _p: i32, _parentState: i32) -> Result<&'arena CondContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::check_thread_stack!(self.cond_rec(_p, _parentState));
        dbt_antlr_runtime::parse_rule!(rec recog = self, _parentctx, |_parentctx| CondContextExt::create(recog.get_arena(), _parentctx, _parentState); _p; {
        let _local_ctx_fn = |recog: &Self| -> &'arena CondContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let _startState = 6;
        let mut _alt: i32;
		/*------- Outer Most Alt 1 -------*/
		{
		loop {
		match recog.base.input.la(1) {
		    LoopSibling_T__1  => {
		        {
		        recog.base.match_token(LoopSibling_T__1, 76, &mut recog.err_handler)?;
		        recog.cond_rec(2, 77)?;
		        }}
		    LoopSibling_ID  => {
		        {
		        recog.base.match_token(LoopSibling_ID, 78, &mut recog.err_handler)?;
		        }}
			_ => {
				recog.base.sync_or_no_alt(79, &mut recog.err_handler)?;
				continue
			}
		}
		break
		}
		let tmp = recog.input.lt(-1);
		recog.base.with_mut_ctx(|ctx| { ctx.set_stop(tmp.map(|t| t as _)); });
		_alt = { let _sdp = recog.base.dfa_predict(8, 92)?; if _sdp == INVALID_ALT { recog.get_interpreter().adaptive_predict(8, 92, &mut recog.base)? } else { _sdp } };
		while { _alt!=2 && _alt!=INVALID_ALT } {
			if _alt==1 {
				recog.trigger_exit_rule_event()?;
				{
				match { let _sdp = recog.base.dfa_predict_sync(7, 90, &mut recog.err_handler)?; _sdp } {
					1 =>{
						{
						/*recRuleAltStartAction*/
						let tmp = CondContextExt::create(recog.get_arena(), _parentctx, _parentState)?;
						let _prevctx = recog.push_new_recursion_context(tmp.into(), _startState)?;

						if !({recog.precpred(None, 4)}) {
							Err(ANTLRError::failed_predicate(&mut recog.base, 81, Some("recog.precpred(None, 4)".to_owned()), None))?;
						}
						recog.base.match_token(LoopSibling_T__1, 82, &mut recog.err_handler)?;
						recog.cond_rec(5, 83)?;
						}
					}
				,
					2 =>{
						{
						/*recRuleAltStartAction*/
						let tmp = CondContextExt::create(recog.get_arena(), _parentctx, _parentState)?;
						let _prevctx = recog.push_new_recursion_context(tmp.into(), _startState)?;

						if !({recog.precpred(None, 3)}) {
							Err(ANTLRError::failed_predicate(&mut recog.base, 84, Some("recog.precpred(None, 3)".to_owned()), None))?;
						}
						recog.base.match_token(LoopSibling_T__8, 85, &mut recog.err_handler)?;
						recog.cond_rec(0, 86)?;
						recog.base.match_token(LoopSibling_T__1, 87, &mut recog.err_handler)?;
						recog.base.match_token(LoopSibling_ID, 88, &mut recog.err_handler)?;
						}
					}

					_ => {}
				}
				} 
			}
			_alt = { let _sdp = recog.base.dfa_predict(8, 94)?; if _sdp == INVALID_ALT { recog.get_interpreter().adaptive_predict(8, 94, &mut recog.base)? } else { _sdp } };
		}
		}
		})
	}
}
//------------------- tail ----------------
pub type TailContextAll<'input, 'arena, Tok = CommonToken<'input>> = TailContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { LoopSiblingParserNodeKind, TailContext, TailContextExt, RULE_tail }

pub trait TailContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    fn tail_all(&self) -> Vec<&'arena TailContextAll<'input, 'arena, Tok>>;
    fn tail(&self, i: usize) -> Option<&'arena TailContextAll<'input, 'arena, Tok>>;
    /// Retrieves all `TerminalNode`s corresponding to token ID in current rule
    fn ID_all(&self) -> Vec<&'arena TerminalNode<'input, 'arena, Tok>>;
    /// Retrieves 'i'th TerminalNode corresponding to token ID, starting from 0.
    /// Returns `None` if number of children corresponding to token ID is less than or equal to `i`.
    fn ID(&self, i: usize) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> TailContextAttrs<'input, 'arena, Tok> for TailContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    fn tail_all(&self) -> Vec<&'arena TailContextAll<'input, 'arena, Tok>> {
        self.children_of_type().collect()
    }
    fn tail(&self, i: usize) -> Option<&'arena TailContextAll<'input, 'arena, Tok>> {
        self.child_of_type(i)
    }
    /// Retrieves all `TerminalNode`s corresponding to token ID in current rule
    fn ID_all(&self) -> Vec<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.tokens_of_type(LoopSibling_ID).collect()
    }
    /// Retrieves 'i'th TerminalNode corresponding to token ID, starting from 0.
    /// Returns `None` if number of children corresponding to token ID is less than or equal to `i`.
    fn ID(&self, i: usize) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(LoopSibling_ID, i)
    }
}

impl<'input, 'arena, Input, TF> LoopSiblingParser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn  tail(&mut self,) -> Result<&'arena TailContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self.tail_rec(0, -1)
	}

	fn tail_rec(&mut self, _p: i32, _parentState: i32) -> Result<&'arena TailContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::check_thread_stack!(self.tail_rec(_p, _parentState));
        dbt_antlr_runtime::parse_rule!(rec recog = self, _parentctx, |_parentctx| TailContextExt::create(recog.get_arena(), _parentctx, _parentState); _p; {
        let _local_ctx_fn = |recog: &Self| -> &'arena TailContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let _startState = 8;
        let mut _alt: i32;
		/*------- Outer Most Alt 1 -------*/
		{
		loop {
		match recog.base.input.la(1) {
		    LoopSibling_T__1  => {
		        {
		        recog.base.match_token(LoopSibling_T__1, 96, &mut recog.err_handler)?;
		        recog.tail_rec(2, 97)?;
		        }}
		    LoopSibling_ID  => {
		        {
		        recog.base.match_token(LoopSibling_ID, 98, &mut recog.err_handler)?;
		        }}
			_ => {
				recog.base.sync_or_no_alt(99, &mut recog.err_handler)?;
				continue
			}
		}
		break
		}
		let tmp = recog.input.lt(-1);
		recog.base.with_mut_ctx(|ctx| { ctx.set_stop(tmp.map(|t| t as _)); });
		_alt = { let _sdp = recog.base.dfa_predict(12, 116)?; if _sdp == INVALID_ALT { recog.get_interpreter().adaptive_predict(12, 116, &mut recog.base)? } else { _sdp } };
		while { _alt!=2 && _alt!=INVALID_ALT } {
			if _alt==1 {
				recog.trigger_exit_rule_event()?;
				{
				match { let _sdp = recog.base.dfa_predict_sync(11, 114, &mut recog.err_handler)?; _sdp } {
					1 =>{
						{
						/*recRuleAltStartAction*/
						let tmp = TailContextExt::create(recog.get_arena(), _parentctx, _parentState)?;
						let _prevctx = recog.push_new_recursion_context(tmp.into(), _startState)?;

						if !({recog.precpred(None, 4)}) {
							Err(ANTLRError::failed_predicate(&mut recog.base, 101, Some("recog.precpred(None, 4)".to_owned()), None))?;
						}
						recog.base.match_token(LoopSibling_T__1, 102, &mut recog.err_handler)?;
						recog.tail_rec(5, 103)?;
						}
					}
				,
					2 =>{
						{
						/*recRuleAltStartAction*/
						let tmp = TailContextExt::create(recog.get_arena(), _parentctx, _parentState)?;
						let _prevctx = recog.push_new_recursion_context(tmp.into(), _startState)?;

						if !({recog.precpred(None, 3)}) {
							Err(ANTLRError::failed_predicate(&mut recog.base, 104, Some("recog.precpred(None, 3)".to_owned()), None))?;
						}
						recog.base.match_token(LoopSibling_T__8, 105, &mut recog.err_handler)?;
						recog.tail_rec(0, 106)?;
						match { let _sdp = recog.base.dfa_predict(10, 112)?; if _sdp == INVALID_ALT { recog.get_interpreter().adaptive_predict(10, 112, &mut recog.base)? } else { _sdp } } {
							x if x == 1 =>{
								{
								recog.base.match_token(LoopSibling_T__1, 107, &mut recog.err_handler)?;
								recog.base.match_token(LoopSibling_ID, 108, &mut recog.err_handler)?;
								recog.base.match_token(LoopSibling_T__1, 109, &mut recog.err_handler)?;
								recog.base.match_token(LoopSibling_ID, 110, &mut recog.err_handler)?;
								recog.base.match_token(LoopSibling_T__6, 111, &mut recog.err_handler)?;
								}
							}

							_ => {}
						}
						}
					}

					_ => {}
				}
				} 
			}
			_alt = { let _sdp = recog.base.dfa_predict(12, 118)?; if _sdp == INVALID_ALT { recog.get_interpreter().adaptive_predict(12, 118, &mut recog.base)? } else { _sdp } };
		}
		}
		})
	}
}
//------------------- prec ----------------
pub type PrecContextAll<'input, 'arena, Tok = CommonToken<'input>> = PrecContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { LoopSiblingParserNodeKind, PrecContext, PrecContextExt, RULE_prec }

pub trait PrecContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    /// Retrieves first TerminalNode corresponding to token ID
    /// Returns `None` if there is no child corresponding to token ID
    fn ID(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    fn prec_all(&self) -> Vec<&'arena PrecContextAll<'input, 'arena, Tok>>;
    fn prec(&self, i: usize) -> Option<&'arena PrecContextAll<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> PrecContextAttrs<'input, 'arena, Tok> for PrecContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    /// Retrieves first TerminalNode corresponding to token ID
    /// Returns `None` if there is no child corresponding to token ID
    fn ID(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(LoopSibling_ID, 0)
    }
    fn prec_all(&self) -> Vec<&'arena PrecContextAll<'input, 'arena, Tok>> {
        self.children_of_type().collect()
    }
    fn prec(&self, i: usize) -> Option<&'arena PrecContextAll<'input, 'arena, Tok>> {
        self.child_of_type(i)
    }
}

impl<'input, 'arena, Input, TF> LoopSiblingParser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn  prec(&mut self,) -> Result<&'arena PrecContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self.prec_rec(0, -1)
	}

	fn prec_rec(&mut self, _p: i32, _parentState: i32) -> Result<&'arena PrecContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::check_thread_stack!(self.prec_rec(_p, _parentState));
        dbt_antlr_runtime::parse_rule!(rec recog = self, _parentctx, |_parentctx| PrecContextExt::create(recog.get_arena(), _parentctx, _parentState); _p; {
        let _local_ctx_fn = |recog: &Self| -> &'arena PrecContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let _startState = 10;
        let mut _alt: i32;
		/*------- Outer Most Alt 1 -------*/
		{
		{
		recog.base.match_token(LoopSibling_ID, 120, &mut recog.err_handler)?;
		}
		let tmp = recog.input.lt(-1);
		recog.base.with_mut_ctx(|ctx| { ctx.set_stop(tmp.map(|t| t as _)); });
		_alt = { let _sdp = recog.base.dfa_predict(14, 136)?; if _sdp == INVALID_ALT { recog.get_interpreter().adaptive_predict(14, 136, &mut recog.base)? } else { _sdp } };
		while { _alt!=2 && _alt!=INVALID_ALT } {
			if _alt==1 {
				recog.trigger_exit_rule_event()?;
				{
				match { let _sdp = recog.base.dfa_predict_sync(13, 134, &mut recog.err_handler)?; if _sdp == INVALID_ALT { recog.base.adaptive_predict_sync(13, 134, &mut recog.err_handler)? } else { _sdp } } {
					1 =>{
						{
						/*recRuleAltStartAction*/
						let tmp = PrecContextExt::create(recog.get_arena(), _parentctx, _parentState)?;
						let _prevctx = recog.push_new_recursion_context(tmp.into(), _startState)?;

						if !({recog.precpred(None, 4)}) {
							Err(ANTLRError::failed_predicate(&mut recog.base, 122, Some("recog.precpred(None, 4)".to_owned()), None))?;
						}
						recog.base.match_token(LoopSibling_T__9, 123, &mut recog.err_handler)?;
						recog.prec_rec(5, 124)?;
						}
					}
				,
					2 =>{
						{
						/*recRuleAltStartAction*/
						let tmp = PrecContextExt::create(recog.get_arena(), _parentctx, _parentState)?;
						let _prevctx = recog.push_new_recursion_context(tmp.into(), _startState)?;

						if !({recog.precpred(None, 3)}) {
							Err(ANTLRError::failed_predicate(&mut recog.base, 125, Some("recog.precpred(None, 3)".to_owned()), None))?;
						}
						recog.base.match_token(LoopSibling_T__10, 126, &mut recog.err_handler)?;
						recog.prec_rec(4, 127)?;
						}
					}
				,
					3 =>{
						{
						/*recRuleAltStartAction*/
						let tmp = PrecContextExt::create(recog.get_arena(), _parentctx, _parentState)?;
						let _prevctx = recog.push_new_recursion_context(tmp.into(), _startState)?;

						if !({recog.precpred(None, 2)}) {
							Err(ANTLRError::failed_predicate(&mut recog.base, 128, Some("recog.precpred(None, 2)".to_owned()), None))?;
						}
						recog.base.match_token(LoopSibling_T__9, 129, &mut recog.err_handler)?;
						recog.prec_rec(0, 130)?;
						recog.base.match_token(LoopSibling_T__11, 131, &mut recog.err_handler)?;
						recog.base.match_token(LoopSibling_ID, 132, &mut recog.err_handler)?;
						}
					}

					_ => {}
				}
				} 
			}
			_alt = { let _sdp = recog.base.dfa_predict(14, 138)?; if _sdp == INVALID_ALT { recog.get_interpreter().adaptive_predict(14, 138, &mut recog.base)? } else { _sdp } };
		}
		}
		})
	}
}

static ATN_SIMULATOR_MANAGER: LazyLock<ATNSimulatorManager> = LazyLock::new(|| ATNSimulatorManager::new_with_static_parser_tables(&_ATN, &_STATIC_PARSER_TABLES));
static _ATN: LazyLock<ATN> = LazyLock::new(|| {
    CompactATNDeserializer::new()
        .deserialize(_serializedATN)
        .expect("invalid compact parser ATN")
});
static _serializedATN: &[u8] = b"\
    ATN\x01\x01\x1c\x8c\x01\x06\0\x0f\0\x04\x04\x04\x04\x04\x02\x01N\x07\
    2\x02\x01V\x072\x02\x01z\x072\x02\x01\x92\x01\x072\x02\x01\xb6\x01\
    \x072\x02\x01\xda\x01\x07!\t\x13\x01\x01\x13\x01\x01\x15\x02\x01\x15\
    \x01\x01\x010\x01\x13\x01\x01\x15\x04\x01\x15\x04\x01\x15\x02\x01\
    \x15\x01\x01\x01$\x01\x15\x06\x01\x13\x02\x01\x15\x01\x01\x01\x1c\
    \x01\x15\x08\x01\x13\x03\x01\x15\x01\x01\x01\x14\x01\x15\n\x01\x13\
    \x04\x01\x15\x01\x01\x01\x0c\x01\x15\x0c\x01\x13\x05\x01\x15\x01\x01\
    \x01\x04C\x02\x06\x015\x01+\x01\x1f\x01\x17\x01\x0f\x01\x07\x08\x01M\
    !\x02\x16\x02\x01\x01\x15\x04\x01#\x01\x06\x04\x01\x05\x04\x1aC\x02\
    \x02\x01\x07\x01\x01\x08\x01\x10\x01\x1a\x08\x01\x15\x04\x01#\x01\
    \x08\n\x01\x1a\x06\x01\x05\x04\x0eE\x02\x02\x01\t\x01\x03\x08\x01\
    \x06\xca\x02\x01\x03\x11\x0c\x02\x01g\t\x01\x03!\x02\x16\x04\x01\x01\
    \x15\x10\x01\x13\x02\x013\x02\x06\x01\x01\n\x01\x15\x04\x01#\x02\x06\
    \x04\x01\x05\x04\x1aC\x02\x03\x01\x0f\x01\x05\x01\x01\x08\x01\x0c\
    \x01\x1a\x08\x01\x15\x04\x01#\x02\x04\n\x05\x02\x01\x05\x08\x01\x06\
    \xca\x02\x01\x03\x11\x0c\x02\x01\x87\x01\t\x01\x03!\x02\x16\x06\x01\
    \x01\x15\x04\x01#\x03\x06\x04\x01\x05\x04\x1aC\x02\x02\x01\x07\x01\
    \x01\x08\x01\x18\x01\x1a\x08\x01\x15\x04\x01#\x03\x10\n\x01\x1a\x06\
    \x01\x15\x12\x01\x13\x03\x01\x15\x04\x01\x15\x1a\x01\x01\x04E\x02\
    \x02\x01\x11\x01\x0b\x08\x01\x06\xca\x02\x01\x03\x11\x0c\x02\x01\xab\
    \x01\t\x01\x03!\x02\x16\x08\x01\x01\x15\x04\x01#\x04\x06\x04\x01\x05\
    \x04\x1aC\x02\x02\x01\x07\x01\x01\x08\x01\x20\x01\x1a\x08\x01\x15\
    \x04\x01#\x04\x18\n\x01\x1a\x06\x01\x15\x12\x01\x03\x04\x0c\x01\x15\
    \x04\x01\x15\x1a\x01\x15\x04\x01\x15\x1a\x01\x05\x04\x0eC\x02\x02\
    \x01\t\x11\x08\x01\x04E\x02\x02\x01\x19\x01\x13\x08\x01\x06\xca\x02\
    \x01\x03\x11\x0c\x02\x01\xd7\x01\t\x01\x03!\x02\x16\n\x01\x01\x15\
    \x1a\x01\x01\x1e\x01\x1a\x08\x01\x15\x14\x01#\x05\x16\n\x01\x1a\x06\
    \x01\x15\x16\x01#\x05\x10\x08\x01\x1a\x04\x01\x15\x14\x01\x13\x05\
    \x01\x15\x18\x01\x15\x1a\x01\x01\x04E\x02\x03\x01\x17\x01\x11\x01\
    \x0b\x08\x01\x06\xca\x02\x01\x03\x11\x0c\x02\x01\xfb\x01\t\x01\x03A\
    \0N\x0c\x0e\x04\x16\x0e\x0e\x16\x04\x0e\x1a\x04\x04$\x04";static _STATIC_PARSER_TABLES: LazyLock<StaticParserTables> = LazyLock::new(|| {
    StaticParserTables::from_image(&_STATIC_PARSER_TABLE_WORDS)
        .expect("invalid static parser DFA table image; regenerate the parser")
});
static _STATIC_PARSER_TABLE_WORDS: [u32; 1159] = [
    1396983361, 4, 1159, 15, 16, 5, 55, 0, 4294967295, 1, 2147483648, 4294967295, 
    2147483649, 4294967295, 6, 2147483650, 4294967295, 9, 10, 2147483651, 
    12, 2147483652, 0, 100, 100, 33, 133, 101, 234, 101, 335, 27, 362, 108, 
    470, 34, 504, 68, 572, 35, 607, 70, 677, 34, 711, 88, 799, 73, 872, 
    40, 912, 40, 952, 73, 0, 2, 2, 5, 6, 11, 1, 12, 14, 6, 20, 2, 22, 25, 
    6, 31, 2, 33, 36, 6, 42, 3, 45, 49, 6, 3, 4, 2, 3, 4, 2, 2, 2, 2, 3, 
    4, 4, 5, 4, 5, 5, 5, 5, 5, 4, 3, 4, 7, 8, 4, 7, 7, 7, 7, 8, 4, 3, 4, 
    11, 8, 4, 11, 11, 11, 11, 8, 4, 2, 3, 4, 13, 14, 15, 4, 13, 13, 13, 
    14, 15, 4, 100, 0, 15, 8, 1, 13, 100, 160, 0, 160, 192, 400, 0, 400, 
    0, 400, 0, 400, 0, 400, 0, 400, 0, 400, 0, 0, 0, 3, 4, 5, 6, 0, 4294967295, 
    0, 0, 1, 0, 0, 0, 2, 65536, 4294967295, 4294967295, 4294901762, 262147, 
    393215, 458758, 65535, 131071, 2147713026, 2147844100, 4294967295, 4294967295, 
    4294967295, 4294901766, 4294934535, 4294967295, 4294967295, 4294967295, 
    4294967295, 589823, 655359, 4294967295, 4294967295, 4294901766, 4294967295, 
    4294967295, 4294934538, 4294901773, 4294967295, 589823, 4294967295, 
    4294967295, 2148204543, 786431, 4294967295, 4294967295, 4294967295, 
    4294967295, 4294967295, 2148401164, 4294934535, 4294967295, 4294967295, 
    4294967295, 4294967295, 2148007935, 2147975178, 4294967295, 4294967295, 
    4294901772, 4294967295, 4294967295, 4294934538, 4294934535, 4294967295, 
    4294967295, 4294967295, 4294967295, 2148007935, 33, 2, 3, 1, 2, 6, 100, 
    112, 0, 112, 120, 132, 0, 132, 0, 132, 0, 132, 0, 132, 0, 132, 0, 132, 
    0, 0, 1, 2, 4294901760, 65535, 4294934529, 4294967295, 2147680255, 101, 
    4294967295, 9, 5, 4294967295, 15, 100, 136, 9, 172, 192, 344, 1, 348, 
    12, 396, 2, 404, 0, 404, 0, 404, 0, 404, 0, 0, 2, 0, 1, 0, 0, 4294967295, 
    3221225473, 0, 2, 0, 2, 0, 2, 1, 0, 0, 1, 4294901760, 4294901761, 196610, 
    4294967295, 4, 4294934529, 163841, 4294967295, 4294967295, 4294934531, 
    4294967295, 4294967295, 4294934529, 4294967295, 4294901764, 4294967295, 
    4294967295, 4294967295, 4294967295, 393215, 4294967295, 2147909633, 
    4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 2147713031, 
    2147942399, 4294901768, 4294967295, 393215, 4294967295, 4294967295, 
    2147745791, 4294967295, 2147942399, 4294967295, 4294967295, 4294967295, 
    4294967295, 4294967295, 5, 12, 43, 49, 60, 63, 69, 77, 83, 97, 103, 
    106, 124, 127, 0, 1, 101, 4294967295, 9, 5, 4294967295, 15, 100, 136, 
    9, 172, 192, 344, 1, 348, 12, 396, 2, 404, 0, 404, 0, 404, 0, 404, 0, 
    0, 2, 0, 0, 0, 4294967295, 3221225473, 1, 0, 2, 0, 2, 2, 1, 0, 0, 0, 
    1, 4294901760, 131073, 4294901763, 4294967295, 4, 4294934529, 163841, 
    4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294934529, 
    4294967295, 4294901763, 4294967295, 4294967295, 4294967295, 4294967295, 
    327679, 4294967295, 2147844097, 4294967295, 4294967295, 4294967295, 
    4294967295, 4294967295, 2147975174, 2147876863, 4294901768, 4294967295, 
    327679, 4294967295, 4294967295, 2148007935, 4294967295, 2147876863, 
    4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4, 12, 43, 
    49, 60, 63, 69, 77, 83, 97, 103, 106, 124, 127, 0, 1, 27, 4294967295, 
    1, 0, 0, 0, 100, 104, 0, 104, 108, 108, 0, 108, 0, 108, 0, 108, 0, 108, 
    0, 108, 0, 108, 0, 2, 65535, 108, 4294967295, 9, 6, 4294967295, 15, 
    100, 136, 9, 172, 192, 372, 1, 376, 12, 424, 2, 432, 0, 432, 0, 432, 
    0, 432, 0, 0, 2, 0, 0, 0, 3221225473, 4294967295, 0, 0, 2, 0, 2, 2, 
    2, 0, 0, 2, 2, 4294901760, 131073, 4294901763, 327679, 5, 4294934529, 
    196607, 4294967295, 4294967295, 2147614719, 4294967295, 4294967295, 
    4294934529, 4294967295, 4294901763, 4294967295, 4294967295, 4294901764, 
    4294967295, 2147876863, 4294967295, 2147942399, 4294967295, 4294967295, 
    524287, 4294967295, 4294967295, 4294934533, 4294967295, 4294901767, 
    4294967295, 4294967295, 4294934534, 4294967295, 589823, 4294967295, 
    2147942399, 4294967295, 4294967295, 2147942399, 4294967295, 4294967295, 
    4294934534, 4294967295, 4294934534, 4294967295, 4294967295, 4294934534, 
    4294967295, 2147876863, 59, 43, 49, 60, 63, 69, 77, 83, 97, 103, 106, 
    124, 127, 0, 1, 34, 7, 3, 1, 2, 8, 100, 112, 0, 112, 120, 136, 0, 136, 
    0, 136, 0, 136, 0, 136, 0, 136, 0, 136, 0, 0, 1, 2, 4294901760, 65535, 
    4294934529, 4294967295, 4294967295, 2147680255, 68, 4294967295, 5, 2, 
    4294967295, 15, 100, 120, 5, 140, 152, 212, 1, 216, 12, 264, 2, 272, 
    0, 272, 0, 272, 0, 272, 0, 0, 2, 0, 1, 3221225473, 2, 0, 2, 0, 0, 4294901760, 
    4294901761, 65535, 4294934529, 196607, 4294967295, 4294967295, 4294967295, 
    4294934531, 4294967295, 4294967295, 4294967295, 4294934531, 4294967295, 
    4294967295, 4294967295, 4294967295, 2147811327, 86, 43, 49, 60, 63, 
    69, 77, 83, 97, 103, 106, 124, 127, 0, 1, 35, 4294967295, 3, 1, 4294967295, 
    4, 100, 112, 3, 124, 132, 140, 0, 140, 0, 140, 0, 140, 0, 140, 0, 140, 
    0, 140, 0, 0, 2, 1, 2, 0, 0, 4294901760, 65535, 4294934529, 2147680255, 
    70, 10, 6, 4, 4294967295, 15, 100, 124, 6, 148, 160, 280, 0, 280, 0, 
    280, 0, 280, 0, 280, 0, 280, 0, 280, 0, 0, 2, 0, 0, 0, 4294967295, 2, 
    0, 2, 2, 2, 0, 4294901760, 131073, 4294901763, 4294934529, 196607, 4294967295, 
    4294967295, 4294967295, 4294934529, 4294967295, 4294967295, 4294967295, 
    4294934529, 4294967295, 4294967295, 4294967295, 4294967295, 262143, 
    4294934529, 327679, 4294967295, 4294967295, 4294967295, 4294934529, 
    4294967295, 4294967295, 4294967295, 4294934529, 4294967295, 4294967295, 
    4294967295, 4294967295, 2147876863, 34, 11, 3, 1, 2, 8, 100, 112, 0, 
    112, 120, 136, 0, 136, 0, 136, 0, 136, 0, 136, 0, 136, 0, 136, 0, 0, 
    1, 2, 4294901760, 65535, 4294934529, 4294967295, 4294967295, 2147680255, 
    88, 4294967295, 7, 4, 4294967295, 15, 100, 128, 7, 156, 172, 292, 1, 
    296, 12, 344, 2, 352, 0, 352, 0, 352, 0, 352, 0, 0, 2, 0, 4294967295, 
    0, 3221225473, 0, 2, 0, 2, 0, 1, 0, 1, 4294901760, 4294901761, 4294901762, 
    3, 4294934529, 196607, 4294967295, 4294967295, 4294967295, 4294934531, 
    4294967295, 4294967295, 4294967295, 4294934531, 4294967295, 4294967295, 
    4294967295, 4294967295, 327679, 4294934533, 458751, 4294967295, 4294967295, 
    4294967295, 4294934531, 4294967295, 4294967295, 4294967295, 4294934531, 
    4294967295, 4294967295, 4294967295, 4294967295, 2147745791, 32, 43, 
    49, 60, 63, 69, 77, 83, 97, 103, 106, 124, 127, 0, 1, 73, 13, 7, 4, 
    4294967295, 15, 100, 128, 7, 156, 172, 292, 0, 292, 0, 292, 0, 292, 
    0, 292, 0, 292, 0, 292, 0, 0, 0, 2, 0, 1, 0, 4294967295, 0, 0, 0, 1, 
    0, 1, 0, 65536, 196607, 262143, 65535, 4294967295, 4294967295, 4294967295, 
    4294967295, 4294967295, 131071, 4294934530, 4294967295, 4294967295, 
    4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 262143, 
    4294934532, 4294967295, 4294967295, 4294967295, 4294967295, 393215, 
    2147876869, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 
    4294967295, 4294967295, 2147942399, 40, 4294967295, 3, 1, 4294967295, 
    14, 100, 112, 3, 124, 132, 160, 0, 160, 0, 160, 0, 160, 0, 160, 0, 160, 
    0, 160, 0, 0, 2, 1, 2, 0, 0, 4294901760, 65535, 4294934529, 4294967295, 
    4294967295, 4294967295, 4294967295, 2147680255, 2147581954, 40, 4294967295, 
    3, 1, 4294967295, 13, 100, 112, 3, 124, 132, 160, 0, 160, 0, 160, 0, 
    160, 0, 160, 0, 160, 0, 160, 0, 0, 2, 1, 2, 0, 0, 4294901760, 65535, 
    4294934529, 4294967295, 4294967295, 4294967295, 4294967295, 2147680255, 
    32770, 73, 4294967295, 7, 4, 4294967295, 15, 100, 128, 7, 156, 172, 
    292, 0, 292, 0, 292, 0, 292, 0, 292, 0, 292, 0, 292, 0, 0, 2, 0, 0, 
    1, 0, 4294967295, 2, 0, 2, 1, 0, 1, 0, 4294901760, 131073, 262143, 65535, 
    4294934529, 4294967295, 4294967295, 4294967295, 4294967295, 196607, 
    2147581953, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 
    4294967295, 4294967295, 262143, 4294934532, 4294967295, 4294967295, 
    4294967295, 4294967295, 393215, 2147876869, 4294967295, 4294967295, 
    4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 2147942399
];