// Generated from FuzzExpr.g4 by dbt-antlr 0.18
use dbt_antlr_runtime::prelude::*;
use dbt_antlr_runtime::atn::ParserATNSimulatorManager as ATNSimulatorManager;
dbt_antlr_runtime::check_version!("0","18");
pub const FuzzExpr_T__0:i32=1; 
pub const FuzzExpr_T__1:i32=2; 
pub const FuzzExpr_T__2:i32=3; 
pub const FuzzExpr_T__3:i32=4; 
pub const FuzzExpr_T__4:i32=5; 
pub const FuzzExpr_T__5:i32=6; 
pub const FuzzExpr_T__6:i32=7; 
pub const FuzzExpr_T__7:i32=8; 
pub const FuzzExpr_T__8:i32=9; 
pub const FuzzExpr_T__9:i32=10; 
pub const FuzzExpr_T__10:i32=11; 
pub const FuzzExpr_T__11:i32=12; 
pub const FuzzExpr_T__12:i32=13; 
pub const FuzzExpr_T__13:i32=14; 
pub const FuzzExpr_T__14:i32=15; 
pub const FuzzExpr_T__15:i32=16; 
pub const FuzzExpr_T__16:i32=17; 
pub const FuzzExpr_ID:i32=18; 
pub const FuzzExpr_INT:i32=19; 
pub const FuzzExpr_WS:i32=20;
pub const FuzzExpr_EOF:i32=EOF;
pub const RULE_s:usize = 0; 
pub const RULE_item:usize = 1; 
pub const RULE_alias:usize = 2; 
pub const RULE_binding:usize = 3; 
pub const RULE_target:usize = 4; 
pub const RULE_name:usize = 5; 
pub const RULE_q:usize = 6; 
pub const RULE_e:usize = 7; 
pub const RULE_atom:usize = 8;
pub const ruleNames: [&'static str; 9] = [
    "s", "item", "alias", "binding", "target", "name", "q", "e", "atom"
];

pub const _LITERAL_NAMES: [Option<&'static str>;18] = [
	None, Some("','"), Some("';'"), Some("'let'"), Some("'alias'"), Some("'as'"), 
	Some("'pick'"), Some("'='"), Some("'.'"), Some("'['"), Some("']'"), Some("'-'"), 
	Some("'^'"), Some("'*'"), Some("'/'"), Some("'+'"), Some("'('"), Some("')'")
];
pub const _SYMBOLIC_NAMES: [Option<&'static str>;21]  = [
	None, None, None, None, None, None, None, None, None, None, None, None, 
	None, None, None, None, None, None, Some("ID"), Some("INT"), Some("WS")
];

static VOCABULARY: LazyLock<Box<dyn Vocabulary>> = LazyLock::new(|| Box::new(VocabularyImpl::new(_LITERAL_NAMES.iter(), _SYMBOLIC_NAMES.iter(), None)));

pub type BaseParserType<'input, 'arena, Input, TF> = BaseParser<'input, 'arena, FuzzExprParserExt<'input, 'arena>, FuzzExprParserNodeKind, Input, TF>;
pub fn parser_simulator_manager() -> &'static ATNSimulatorManager { &ATN_SIMULATOR_MANAGER }

pub struct FuzzExprParser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
	base: BaseParserType<'input, 'arena, Input, TF>,
    err_handler: ErrorStrategyDelegate<'input, 'arena, TF, BaseParserType<'input, 'arena, Input, TF>>,
}

impl<'input, 'arena, Input, TF> FuzzExprParser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    fn with_delegate(arena: &'arena Arena, input: Input, err_handler: ErrorStrategyDelegate<'input, 'arena, TF, BaseParserType<'input, 'arena, Input, TF>>) -> Self {
		Self {
			base: BaseParser::new_base_parser(
				arena, input,
				FuzzExprParserExt {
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
        L: ParseTreeListener<'arena, FuzzExprParserNodeKind, TF::Tok> + 'static,
    {
        let id = ListenerId::new(&listener);
        self.base.add_dyn_parse_listener(listener);
        id
    }
}
pub struct FuzzExprTreeWalker;
impl FuzzExprTreeWalker
{
    pub fn walk<'input, 'arena, Tok, L, T>(
        listener: Box<L>,
        tree: &'arena T,
    ) -> Result<Box<L>, ANTLRError>
    where
        'input: 'arena,
        L: ParseTreeListener<'arena, FuzzExprParserNodeKind, Tok> + 'static,
        T: NodeInner<'input, 'arena, FuzzExprParserNodeKind, Tok>,
        Tok: Token + 'input,
    {
        let listener_ptr = Box::into_raw(listener);
        let listener = unsafe { Box::from_raw(listener_ptr as *mut <FuzzExprParserNodeKind as NodeKindType<Tok>>::Listener) };
        let listener = ParseTreeWalker::walk(listener, tree.as_node())?;
        Ok(unsafe { Box::from_raw(Box::into_raw(listener) as *mut L) } )
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u16)]
pub enum FuzzExprParserNodeKind {
    Error = 0,
    Terminal = 1,
    SContext = 2,
    ItemContext = 3,
    AliasContext = 4,
    BindingContext = 5,
    TargetContext = 6,
    NameContext = 7,
    QContext = 8,
    EContext = 9,
    AtomContext = 10,
}
pub type FuzzExprParserNode<'input, 'arena, Tok = CommonToken<'input>> = TreeNode<'input, 'arena, FuzzExprParserNodeKind, Tok>;

dbt_antlr_runtime::impl_deref! { parser => FuzzExprParser }
dbt_antlr_runtime::impl_node_kind! { FuzzExprParserNodeKind {
; SContext(), ItemContext(), AliasContext(), BindingContext(), TargetContext(), NameContext(), QContext(), EContext(), AtomContext(), 
    }; 
}

pub struct FuzzExprParserExt<'input, 'arena> {
	_pd: PhantomData<(&'input str, &'arena ())>,
}

impl<'input, 'arena> FuzzExprParserExt<'input, 'arena> {
}

dbt_antlr_runtime::impl_parser_recog! { FuzzExprParserExt, FuzzExprParserNodeKind, "FuzzExpr.g4"; sempred (FuzzExprParserNode<'input, 'arena, TF::Tok>, FuzzExprParser) { 7 => e_sempred, } }

impl<'input, 'arena, Input, TF> FuzzExprParser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
	fn e_sempred(_ctx: Option<&'arena EContext<'input, 'arena, TF::Tok>>, pred_index:i32, recog: &mut <Self as Deref>::Target) -> bool
	 {
		match pred_index {
	        0 => {
			recog.precpred(None, 6)
		    }
	        1 => {
			recog.precpred(None, 4)
		    }
	        2 => {
			recog.precpred(None, 3)
		    }
	        3 => {
			recog.precpred(None, 2)
		    }
		    _ => true
		}
	}
}
//------------------- s ----------------
pub type SContextAll<'input, 'arena, Tok = CommonToken<'input>> = SContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { FuzzExprParserNodeKind, SContext, SContextExt, RULE_s }

pub trait SContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    fn item_all(&self) -> Vec<&'arena ItemContextAll<'input, 'arena, Tok>>;
    fn item(&self, i: usize) -> Option<&'arena ItemContextAll<'input, 'arena, Tok>>;
    /// Retrieves first TerminalNode corresponding to token EOF
    /// Returns `None` if there is no child corresponding to token EOF
    fn EOF(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    fn binding(&self) -> Option<&'arena BindingContextAll<'input, 'arena, Tok>>;
    fn alias(&self) -> Option<&'arena AliasContextAll<'input, 'arena, Tok>>;
    fn name(&self) -> Option<&'arena NameContextAll<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> SContextAttrs<'input, 'arena, Tok> for SContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    fn item_all(&self) -> Vec<&'arena ItemContextAll<'input, 'arena, Tok>> {
        self.children_of_type().collect()
    }
    fn item(&self, i: usize) -> Option<&'arena ItemContextAll<'input, 'arena, Tok>> {
        self.child_of_type(i)
    }
    /// Retrieves first TerminalNode corresponding to token EOF
    /// Returns `None` if there is no child corresponding to token EOF
    fn EOF(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(FuzzExpr_EOF, 0)
    }
    fn binding(&self) -> Option<&'arena BindingContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    fn alias(&self) -> Option<&'arena AliasContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    fn name(&self) -> Option<&'arena NameContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
}

impl<'input, 'arena, Input, TF> FuzzExprParser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn s(&mut self,) -> Result<&'arena SContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._s(-1)
	}

	fn _s(&mut self, _invoking_state: i32) -> Result<&'arena SContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| SContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena SContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		loop {
		match recog.base.input.la(1) {
		    FuzzExpr_T__4 |FuzzExpr_T__10 |FuzzExpr_T__15 |FuzzExpr_ID |FuzzExpr_INT  => {
		        /*------- Outer Most Alt 1 -------*/
		        {
		        recog._item(18)?;
		        _la = recog.base.input.la(1);
		        while !(_la==FuzzExpr_T__0) && !(_la==FuzzExpr_EOF || _la==FuzzExpr_T__1) && recog.err_handler.sync(&mut recog.base, 23)? {
		        	_la = recog.base.input.la(1);
		        }
		        while _la==FuzzExpr_T__0 {
		        	{
		        	{
		        	recog.base.match_token(FuzzExpr_T__0, 19, &mut recog.err_handler)?;
		        	recog._item(20)?;
		        	}
		        	}
		        	_la = recog.base.input.la(1);
		        	while !(_la==FuzzExpr_T__0) && !(_la==FuzzExpr_EOF || _la==FuzzExpr_T__1) && recog.err_handler.sync(&mut recog.base, 25)? {
		        		_la = recog.base.input.la(1);
		        	}
		        }
		        _la = recog.base.input.la(1);
		        while !(_la==FuzzExpr_T__1) && !(_la==FuzzExpr_EOF) && recog.err_handler.sync(&mut recog.base, 27)? {
		        	_la = recog.base.input.la(1);
		        }
		        if _la==FuzzExpr_T__1 {
		        	{
		        	recog.base.match_token(FuzzExpr_T__1, 26, &mut recog.err_handler)?;
		        	}
		        }

		        recog.base.match_token(FuzzExpr_EOF, 29, &mut recog.err_handler)?;
		        }}
		    FuzzExpr_T__2  => {
		        /*------- Outer Most Alt 2 -------*/
		        {
		        recog.base.match_token(FuzzExpr_T__2, 31, &mut recog.err_handler)?;
		        recog._binding(32)?;
		        recog.base.match_token(FuzzExpr_EOF, 33, &mut recog.err_handler)?;
		        }}
		    FuzzExpr_T__3  => {
		        /*------- Outer Most Alt 3 -------*/
		        {
		        recog.base.match_token(FuzzExpr_T__3, 35, &mut recog.err_handler)?;
		        recog._alias(36)?;
		        recog.base.match_token(FuzzExpr_T__4, 37, &mut recog.err_handler)?;
		        recog._name(38)?;
		        recog.base.match_token(FuzzExpr_EOF, 39, &mut recog.err_handler)?;
		        }}
		    FuzzExpr_T__5  => {
		        /*------- Outer Most Alt 4 -------*/
		        {
		        recog.base.match_token(FuzzExpr_T__5, 41, &mut recog.err_handler)?;
		        recog._alias(42)?;
		        recog.base.match_token(FuzzExpr_EOF, 43, &mut recog.err_handler)?;
		        }}
			_ => {
				recog.base.sync_or_no_alt(45, &mut recog.err_handler)?;
				continue
			}
		}
		break
		}
		})
	}
}
//------------------- item ----------------
pub type ItemContextAll<'input, 'arena, Tok = CommonToken<'input>> = ItemContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { FuzzExprParserNodeKind, ItemContext, ItemContextExt, RULE_item }

pub trait ItemContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    fn e(&self) -> Option<&'arena EContextAll<'input, 'arena, Tok>>;
    fn name(&self) -> Option<&'arena NameContextAll<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> ItemContextAttrs<'input, 'arena, Tok> for ItemContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    fn e(&self) -> Option<&'arena EContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    fn name(&self) -> Option<&'arena NameContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
}

impl<'input, 'arena, Input, TF> FuzzExprParser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn item(&mut self,) -> Result<&'arena ItemContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._item(-1)
	}

	fn _item(&mut self, _invoking_state: i32) -> Result<&'arena ItemContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| ItemContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena ItemContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		match {
			let _vap = recog.base.dfa_predict_virtual_sync(3, 52, &mut recog.err_handler)?;
			match _vap {
				65536 => dbt_antlr_runtime::shared_descent!(
					recog,
					call_sites: &[47, 51],
					prefix: 0,
					rule: RULE_e,
					invoke: e_rec(0, 47),
					tails: { FuzzExpr_T__4  => 1, },
					default: 2,
					fallback: recog.get_interpreter().adaptive_predict(3, 52, &mut recog.base)?,
				),
				INVALID_ALT => recog.base.adaptive_predict_sync(3, 52, &mut recog.err_handler)?,
				_vap => _vap,
			}
		} {
			1 =>{
				/*------- Outer Most Alt 1 -------*/
				{
				recog.e_rec(0, 47)?;
				recog.base.match_token(FuzzExpr_T__4, 48, &mut recog.err_handler)?;
				recog._name(49)?;
				}
			}
		,
			2 =>{
				/*------- Outer Most Alt 2 -------*/
				{
				recog.e_rec(0, 51)?;
				}
			}

			_ => {}
		}
		})
	}
}
//------------------- alias ----------------
pub type AliasContextAll<'input, 'arena, Tok = CommonToken<'input>> = AliasContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { FuzzExprParserNodeKind, AliasContext, AliasContextExt, RULE_alias }

pub trait AliasContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    fn e(&self) -> Option<&'arena EContextAll<'input, 'arena, Tok>>;
    fn name(&self) -> Option<&'arena NameContextAll<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> AliasContextAttrs<'input, 'arena, Tok> for AliasContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    fn e(&self) -> Option<&'arena EContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    fn name(&self) -> Option<&'arena NameContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
}

impl<'input, 'arena, Input, TF> FuzzExprParser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn alias(&mut self,) -> Result<&'arena AliasContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._alias(-1)
	}

	fn _alias(&mut self, _invoking_state: i32) -> Result<&'arena AliasContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| AliasContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena AliasContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		match { let _sdp = recog.base.dfa_predict_sync(4, 59, &mut recog.err_handler)?; if _sdp == INVALID_ALT { recog.base.adaptive_predict_sync(4, 59, &mut recog.err_handler)? } else { _sdp } } {
			1 =>{
				/*------- Outer Most Alt 1 -------*/
				{
				recog.e_rec(0, 54)?;
				recog.base.match_token(FuzzExpr_T__4, 55, &mut recog.err_handler)?;
				recog._name(56)?;
				}
			}
		,
			2 =>{
				/*------- Outer Most Alt 2 -------*/
				{
				recog.e_rec(0, 58)?;
				}
			}

			_ => {}
		}
		})
	}
}
//------------------- binding ----------------
pub type BindingContextAll<'input, 'arena, Tok = CommonToken<'input>> = BindingContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { FuzzExprParserNodeKind, BindingContext, BindingContextExt, RULE_binding }

pub trait BindingContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    fn target(&self) -> Option<&'arena TargetContextAll<'input, 'arena, Tok>>;
    fn e(&self) -> Option<&'arena EContextAll<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> BindingContextAttrs<'input, 'arena, Tok> for BindingContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    fn target(&self) -> Option<&'arena TargetContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    fn e(&self) -> Option<&'arena EContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
}

impl<'input, 'arena, Input, TF> FuzzExprParser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn binding(&mut self,) -> Result<&'arena BindingContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._binding(-1)
	}

	fn _binding(&mut self, _invoking_state: i32) -> Result<&'arena BindingContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| BindingContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena BindingContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		match { let _sdp = recog.base.dfa_predict_sync(5, 66, &mut recog.err_handler)?; if _sdp == INVALID_ALT { recog.base.adaptive_predict_sync(5, 66, &mut recog.err_handler)? } else { _sdp } } {
			1 =>{
				/*------- Outer Most Alt 1 -------*/
				{
				recog._target(61)?;
				recog.base.match_token(FuzzExpr_T__6, 62, &mut recog.err_handler)?;
				recog.e_rec(0, 63)?;
				}
			}
		,
			2 =>{
				/*------- Outer Most Alt 2 -------*/
				{
				recog.e_rec(0, 65)?;
				}
			}

			_ => {}
		}
		})
	}
}
//------------------- target ----------------
pub type TargetContextAll<'input, 'arena, Tok = CommonToken<'input>> = TargetContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { FuzzExprParserNodeKind, TargetContext, TargetContextExt, RULE_target }

pub trait TargetContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    fn e(&self) -> Option<&'arena EContextAll<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> TargetContextAttrs<'input, 'arena, Tok> for TargetContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    fn e(&self) -> Option<&'arena EContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
}

impl<'input, 'arena, Input, TF> FuzzExprParser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn target(&mut self,) -> Result<&'arena TargetContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._target(-1)
	}

	fn _target(&mut self, _invoking_state: i32) -> Result<&'arena TargetContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| TargetContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena TargetContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		/*------- Outer Most Alt 1 -------*/
		{
		recog.e_rec(0, 68)?;
		}
		})
	}
}
//------------------- name ----------------
pub type NameContextAll<'input, 'arena, Tok = CommonToken<'input>> = NameContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { FuzzExprParserNodeKind, NameContext, NameContextExt, RULE_name }

pub trait NameContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    /// Retrieves first TerminalNode corresponding to token ID
    /// Returns `None` if there is no child corresponding to token ID
    fn ID(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> NameContextAttrs<'input, 'arena, Tok> for NameContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    /// Retrieves first TerminalNode corresponding to token ID
    /// Returns `None` if there is no child corresponding to token ID
    fn ID(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(FuzzExpr_ID, 0)
    }
}

impl<'input, 'arena, Input, TF> FuzzExprParser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn name(&mut self,) -> Result<&'arena NameContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._name(-1)
	}

	fn _name(&mut self, _invoking_state: i32) -> Result<&'arena NameContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| NameContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena NameContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		/*------- Outer Most Alt 1 -------*/
		{
		_la = recog.base.input.la(1);
		if { !(_la==FuzzExpr_T__4 || _la==FuzzExpr_ID) } {
			recog.err_handler.recover_inline(&mut recog.base, 70)?;
		}
		else {
			if recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
			recog.err_handler.report_match(&mut recog.base);
			recog.base.consume(&mut recog.err_handler)?;
		}
		}
		})
	}
}
//------------------- q ----------------
pub type QContextAll<'input, 'arena, Tok = CommonToken<'input>> = QContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { FuzzExprParserNodeKind, QContext, QContextExt, RULE_q }

pub trait QContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    fn name_all(&self) -> Vec<&'arena NameContextAll<'input, 'arena, Tok>>;
    fn name(&self, i: usize) -> Option<&'arena NameContextAll<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> QContextAttrs<'input, 'arena, Tok> for QContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    fn name_all(&self) -> Vec<&'arena NameContextAll<'input, 'arena, Tok>> {
        self.children_of_type().collect()
    }
    fn name(&self, i: usize) -> Option<&'arena NameContextAll<'input, 'arena, Tok>> {
        self.child_of_type(i)
    }
}

impl<'input, 'arena, Input, TF> FuzzExprParser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn q(&mut self,) -> Result<&'arena QContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._q(-1)
	}

	fn _q(&mut self, _invoking_state: i32) -> Result<&'arena QContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| QContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena QContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
        let mut _alt: i32;
		/*------- Outer Most Alt 1 -------*/
		{
		recog._name(72)?;
		_alt = { let _sdp = recog.base.dfa_predict(6, 77)?; _sdp };
		while { _alt!=2 && _alt!=INVALID_ALT } {
			if _alt==1 {
				{
				{
				recog.base.match_token(FuzzExpr_T__7, 73, &mut recog.err_handler)?;
				recog._name(74)?;
				}
				} 
			}
			_alt = { let _sdp = recog.base.dfa_predict(6, 79)?; _sdp };
		}
		}
		})
	}
}
//------------------- e ----------------
pub type EContextAll<'input, 'arena, Tok = CommonToken<'input>> = EContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { FuzzExprParserNodeKind, EContext, EContextExt, RULE_e }

pub trait EContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    fn e_all(&self) -> Vec<&'arena EContextAll<'input, 'arena, Tok>>;
    fn e(&self, i: usize) -> Option<&'arena EContextAll<'input, 'arena, Tok>>;
    fn atom(&self) -> Option<&'arena AtomContextAll<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> EContextAttrs<'input, 'arena, Tok> for EContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    fn e_all(&self) -> Vec<&'arena EContextAll<'input, 'arena, Tok>> {
        self.children_of_type().collect()
    }
    fn e(&self, i: usize) -> Option<&'arena EContextAll<'input, 'arena, Tok>> {
        self.child_of_type(i)
    }
    fn atom(&self) -> Option<&'arena AtomContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
}

impl<'input, 'arena, Input, TF> FuzzExprParser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn  e(&mut self,) -> Result<&'arena EContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self.e_rec(0, -1)
	}

	fn e_rec(&mut self, _p: i32, _parentState: i32) -> Result<&'arena EContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		if let Some(_node) = self.base.resume_take(RULE_e, _parentState)? {
		    return Ok(_node.as_rule_context().unwrap());
		}
        dbt_antlr_runtime::check_thread_stack!(self.e_rec(_p, _parentState));
        dbt_antlr_runtime::parse_rule!(rec recog = self, _parentctx, |_parentctx| EContextExt::create(recog.get_arena(), _parentctx, _parentState); _p; {
        let _local_ctx_fn = |recog: &Self| -> &'arena EContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let _startState = 14;
		let mut _la: i32 = -1;
        let mut _alt: i32;
		/*------- Outer Most Alt 1 -------*/
		{
		loop {
		match recog.base.input.la(1) {
		    FuzzExpr_T__10  => {
		        {
		        recog.base.match_token(FuzzExpr_T__10, 81, &mut recog.err_handler)?;
		        recog.e_rec(5, 82)?;
		        }}
		    FuzzExpr_T__4 |FuzzExpr_T__15 |FuzzExpr_ID |FuzzExpr_INT  => {
		        {
		        recog._atom(83)?;
		        }}
			_ => {
				recog.base.sync_or_no_alt(84, &mut recog.err_handler)?;
				continue
			}
		}
		break
		}
		let tmp = recog.input.lt(-1);
		recog.base.with_mut_ctx(|ctx| { ctx.set_stop(tmp.map(|t| t as _)); });
		_alt = { let _sdp = recog.base.dfa_predict(9, 102)?; _sdp };
		while { _alt!=2 && _alt!=INVALID_ALT } {
			if _alt==1 {
				recog.trigger_exit_rule_event()?;
				{
				match { let _sdp = recog.base.dfa_predict_sync(8, 100, &mut recog.err_handler)?; _sdp } {
					1 =>{
						{
						/*recRuleAltStartAction*/
						let tmp = EContextExt::create(recog.get_arena(), _parentctx, _parentState)?;
						let _prevctx = recog.push_new_recursion_context(tmp.into(), _startState)?;

						if !({recog.precpred(None, 6)}) {
							Err(ANTLRError::failed_predicate(&mut recog.base, 86, Some("recog.precpred(None, 6)".to_owned()), None))?;
						}
						recog.base.match_token(FuzzExpr_T__8, 87, &mut recog.err_handler)?;
						recog.e_rec(0, 88)?;
						recog.base.match_token(FuzzExpr_T__9, 89, &mut recog.err_handler)?;
						}
					}
				,
					2 =>{
						{
						/*recRuleAltStartAction*/
						let tmp = EContextExt::create(recog.get_arena(), _parentctx, _parentState)?;
						let _prevctx = recog.push_new_recursion_context(tmp.into(), _startState)?;

						if !({recog.precpred(None, 4)}) {
							Err(ANTLRError::failed_predicate(&mut recog.base, 91, Some("recog.precpred(None, 4)".to_owned()), None))?;
						}
						recog.base.match_token(FuzzExpr_T__11, 92, &mut recog.err_handler)?;
						recog.e_rec(4, 93)?;
						}
					}
				,
					3 =>{
						{
						/*recRuleAltStartAction*/
						let tmp = EContextExt::create(recog.get_arena(), _parentctx, _parentState)?;
						let _prevctx = recog.push_new_recursion_context(tmp.into(), _startState)?;

						if !({recog.precpred(None, 3)}) {
							Err(ANTLRError::failed_predicate(&mut recog.base, 94, Some("recog.precpred(None, 3)".to_owned()), None))?;
						}
						_la = recog.base.input.la(1);
						if { !(_la==FuzzExpr_T__12 || _la==FuzzExpr_T__13) } {
							recog.err_handler.recover_inline(&mut recog.base, 95)?;
						}
						else {
							if recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
							recog.err_handler.report_match(&mut recog.base);
							recog.base.consume(&mut recog.err_handler)?;
						}
						recog.e_rec(4, 96)?;
						}
					}
				,
					4 =>{
						{
						/*recRuleAltStartAction*/
						let tmp = EContextExt::create(recog.get_arena(), _parentctx, _parentState)?;
						let _prevctx = recog.push_new_recursion_context(tmp.into(), _startState)?;

						if !({recog.precpred(None, 2)}) {
							Err(ANTLRError::failed_predicate(&mut recog.base, 97, Some("recog.precpred(None, 2)".to_owned()), None))?;
						}
						_la = recog.base.input.la(1);
						if { !(_la==FuzzExpr_T__10 || _la==FuzzExpr_T__14) } {
							recog.err_handler.recover_inline(&mut recog.base, 98)?;
						}
						else {
							if recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
							recog.err_handler.report_match(&mut recog.base);
							recog.base.consume(&mut recog.err_handler)?;
						}
						recog.e_rec(3, 99)?;
						}
					}

					_ => {}
				}
				} 
			}
			_alt = { let _sdp = recog.base.dfa_predict(9, 104)?; _sdp };
		}
		}
		})
	}
}
//------------------- atom ----------------
pub type AtomContextAll<'input, 'arena, Tok = CommonToken<'input>> = AtomContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { FuzzExprParserNodeKind, AtomContext, AtomContextExt, RULE_atom }

pub trait AtomContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    fn q(&self) -> Option<&'arena QContextAll<'input, 'arena, Tok>>;
    /// Retrieves first TerminalNode corresponding to token INT
    /// Returns `None` if there is no child corresponding to token INT
    fn INT(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    fn e_all(&self) -> Vec<&'arena EContextAll<'input, 'arena, Tok>>;
    fn e(&self, i: usize) -> Option<&'arena EContextAll<'input, 'arena, Tok>>;
    /// Retrieves first TerminalNode corresponding to token ID
    /// Returns `None` if there is no child corresponding to token ID
    fn ID(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> AtomContextAttrs<'input, 'arena, Tok> for AtomContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    fn q(&self) -> Option<&'arena QContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    /// Retrieves first TerminalNode corresponding to token INT
    /// Returns `None` if there is no child corresponding to token INT
    fn INT(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(FuzzExpr_INT, 0)
    }
    fn e_all(&self) -> Vec<&'arena EContextAll<'input, 'arena, Tok>> {
        self.children_of_type().collect()
    }
    fn e(&self, i: usize) -> Option<&'arena EContextAll<'input, 'arena, Tok>> {
        self.child_of_type(i)
    }
    /// Retrieves first TerminalNode corresponding to token ID
    /// Returns `None` if there is no child corresponding to token ID
    fn ID(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(FuzzExpr_ID, 0)
    }
}

impl<'input, 'arena, Input, TF> FuzzExprParser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn atom(&mut self,) -> Result<&'arena AtomContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._atom(-1)
	}

	fn _atom(&mut self, _invoking_state: i32) -> Result<&'arena AtomContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| AtomContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena AtomContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		match { let _sdp = recog.base.dfa_predict_sync(12, 124, &mut recog.err_handler)?; _sdp } {
			1 =>{
				/*------- Outer Most Alt 1 -------*/
				{
				recog._q(105)?;
				}
			}
		,
			2 =>{
				/*------- Outer Most Alt 2 -------*/
				{
				recog.base.match_token(FuzzExpr_INT, 106, &mut recog.err_handler)?;
				}
			}
		,
			3 =>{
				/*------- Outer Most Alt 3 -------*/
				{
				recog.base.match_token(FuzzExpr_T__15, 107, &mut recog.err_handler)?;
				recog.e_rec(0, 108)?;
				recog.base.match_token(FuzzExpr_T__16, 109, &mut recog.err_handler)?;
				}
			}
		,
			4 =>{
				/*------- Outer Most Alt 4 -------*/
				{
				recog.base.match_token(FuzzExpr_ID, 111, &mut recog.err_handler)?;
				recog.base.match_token(FuzzExpr_T__15, 112, &mut recog.err_handler)?;
				_la = recog.base.input.la(1);
				while !((((_la) & !0x3f) == 0 && ((1u64 << _la) & 854048) != 0)) && !(_la==FuzzExpr_T__16) && recog.err_handler.sync(&mut recog.base, 121)? {
					_la = recog.base.input.la(1);
				}
				if (((_la) & !0x3f) == 0 && ((1u64 << _la) & 854048) != 0) {
					{
					recog.e_rec(0, 113)?;
					_la = recog.base.input.la(1);
					while !(_la==FuzzExpr_T__0) && !(_la==FuzzExpr_T__16) && recog.err_handler.sync(&mut recog.base, 118)? {
						_la = recog.base.input.la(1);
					}
					while _la==FuzzExpr_T__0 {
						{
						{
						recog.base.match_token(FuzzExpr_T__0, 114, &mut recog.err_handler)?;
						recog.e_rec(0, 115)?;
						}
						}
						_la = recog.base.input.la(1);
						while !(_la==FuzzExpr_T__0) && !(_la==FuzzExpr_T__16) && recog.err_handler.sync(&mut recog.base, 120)? {
							_la = recog.base.input.la(1);
						}
					}
					}
				}

				recog.base.match_token(FuzzExpr_T__16, 123, &mut recog.err_handler)?;
				}
			}

			_ => {}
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
const _serializedATN: &[u8] = b"\
    ATN\x01\x01\x15\x7f\t\x03\r\x02\x06\0\r\0\x01\x0e\x01\x02\x0c\0\x04\
    \0\0\x04\x04\x04\x04\x04\x04\x04\x04\x02\x01Z\x07\"\x02\x01d\x07\"\
    \x02\x01n\x07\"\x02\x01x\x07\"\x02\x01x\x07\"\x02\x01x\x07\"\x02\x01\
    x\x072\x02\x01\x8c\x01\x07\"\x02\x01\xd8\x01\x07!\x0f\x03\x01\n\x01\
    \x15\x02\x01\x03\x01\x04\x05\x02\x01\x03\x08\x01\x06J\x02\x01\x03\
    \x11\x0c\x02\x01\x06\t\x01\x03\x01\x05\x04\x03C\x02\x02\x01\x01\x11\
    \x08\x11\x01\x15\0\x01\x01\x20\x01\x15\x04\x01\x13\x03\x01\x15\0\x01\
    \x01\x18\x01\x15\x05\x01\x13\x02\x01\x15\x06\x01\x13\x05\x01\x15\0\
    \x01\x01\x0c\x01\x15\x07\x01\x13\x02\x01\x15\0\x01\x01\x04C\x02\x04\
    \x015\x01\x1b\x01\x13\x01\x07\x08\x01Y!\x02\x13\x07\x01\x15\x06\x01\
    \x13\x05\x01\x01\x06\x01\x03\x07\x04C\x02\x02\x01\t\x01\x01\x08\x01c\
    !\x02\x13\x07\x01\x15\x06\x01\x13\x05\x01\x01\x06\x01\x03\x07\x04C\
    \x02\x02\x01\t\x01\x01\x08\x01m!\x02\x13\x04\x01\x15\x08\x01\x13\x07\
    \x01\x01\x06\x01\x03\x07\x04C\x02\x02\x01\t\x01\x01\x08\x01w!\x02\
    \x13\x07\x01\x01w!\x02\x17\0\x01\x01w!\x02\x03\x05\n\x01\x15\t\x01\
    \x03\x05\x04\x05\x02\x01\x03\x08\x01\x06J\x02\x01\x03\x11\x0c\x02\
    \x01\x81\x01\t\x01\x03!\x02\x16\x08\0\x01\x15\x0c\x01#\x07\x06\n\x01\
    \x03\x08\x04C\x02\x02\x01\x07\x01\x01\x08\x01\"\x01\x1a\x0c\x01\x15\
    \n\x01\x13\x07\x01\x15\x0b\x01\x01\x16\x01\x1a\x08\x01\x15\r\x01#\
    \x07\x10\x08\x01\x1a\x06\x01\x17\x01\x01#\x07\n\x08\x01\x1a\x04\x01\
    \x17\x02\x01#\x07\x04\x06E\x02\x04\x01\x1b\x01\x11\x01\x0b\x01\x05\
    \x08\x01\x06\xca\x02\x01\x03\x11\x0c\x02\x01\xaf\x01\t\x01\x03!\x02\
    \x03\x06(\x01\x05&\x14\x01\x15\x11\x01\x13\x07\x01\x15\x12\x01\x01\
    \x1e\x01\x15\x13\x01\x05\x12\x11\x01\x03\x07\n\x01\x15\x02\x01\x03\
    \x07\x04\x05\x02\x01\x03\x08\x01\x06J\x02\x01\x03\x11\x0c\x02\x01\
    \x06\t\x01\x03C\x02\x02\x01\x0f\x11\x08\x11\x01\x05\x04\x12C\x02\x04\
    \x01%\x01#\x01!\x01\x19\x08\x01\xd7\x01A\0.\x08$\x0e\x0e\x0e\x16\x0e\
    \x20\x04\x20\x06\x06";static _STATIC_PARSER_TABLES: LazyLock<StaticParserTables> = LazyLock::new(|| {
    StaticParserTables::from_image(&_STATIC_PARSER_TABLE_WORDS)
        .expect("invalid static parser DFA table image; regenerate the parser")
});
static _STATIC_PARSER_TABLE_WORDS: [u32; 1272] = [
    1396983361, 4, 1272, 13, 11, 1, 17, 4294967295, 4294967295, 4294967295, 
    0, 1, 2, 3, 4294967295, 4, 2147483648, 4294967295, 4294967295, 10, 0, 
    205, 205, 342, 547, 321, 868, 43, 911, 37, 948, 43, 991, 43, 1034, 43, 
    1077, 43, 1120, 27, 1147, 61, 0, 4, 4, 9, 8, 2, 3, 4, 6, 5, 6, 7, 8, 
    9, 5, 5, 5, 6, 7, 8, 8, 9, 205, 3, 17, 13, 4294967295, 21, 100, 168, 
    17, 236, 272, 820, 0, 820, 0, 820, 0, 820, 0, 820, 0, 820, 0, 820, 0, 
    0, 0, 65536, 0, 0, 2, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 4294967295, 0, 2, 
    0, 2, 2, 0, 0, 0, 0, 0, 0, 0, 0, 2, 2, 2, 0, 65536, 196607, 4294901763, 
    327679, 393221, 524295, 655369, 786443, 65535, 4294967295, 4294967295, 
    4294967295, 4294901761, 4294967295, 4294967295, 4294934530, 4294967295, 
    2147680255, 262143, 2147811332, 2147876863, 4294934533, 2147942399, 
    4294967295, 458761, 589823, 524296, 524296, 4294967295, 4294967295, 
    4294934533, 2147844101, 4294967295, 4294934534, 655359, 4294901767, 
    524296, 524296, 2147614728, 4294967295, 2147876863, 2147876863, 4294934533, 
    2147942399, 4294967295, 524287, 589823, 524296, 524296, 4294967295, 
    4294967295, 4294967295, 4294967295, 4294967295, 4294901770, 4294967295, 
    4294967295, 4294934530, 4294967295, 2147680255, 786431, 4294901772, 
    4294967295, 4294967295, 917503, 4294967295, 4294967295, 2147680255, 
    4294967295, 4294967295, 4294934530, 983054, 4294967295, 4294967295, 
    4294967295, 4294901761, 4294967295, 4294967295, 4294967295, 4294967295, 
    4294967295, 131071, 4294967295, 4294967295, 4294967295, 4294967295, 
    4294967295, 2147647490, 2147614724, 2147647490, 2147647490, 4294967295, 
    4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 2147680255, 
    294914, 2147647490, 2147647490, 2147647490, 4294967295, 4294967295, 
    4294967295, 4294967295, 4294967295, 4294967295, 2147680255, 2147614724, 
    2147647490, 2147647490, 4294967295, 4294967295, 4294934533, 2147844101, 
    4294967295, 4294934534, 2147680255, 4294934530, 2148532232, 2148565008, 
    4294901768, 4294967295, 2147876863, 2147876863, 4294934533, 2147942399, 
    4294967295, 2147647490, 589823, 2148565008, 557072, 4294934530, 4294967295, 
    4294934533, 2147844101, 4294967295, 4294934534, 4294967295, 4294934530, 
    2148532232, 2148565008, 4294901768, 4294967295, 65535, 342, 4, 21, 15, 
    4294967295, 21, 100, 184, 21, 268, 312, 944, 0, 944, 0, 944, 0, 944, 
    2, 984, 20, 1144, 20, 1304, 4, 0, 0, 4294967295, 0, 0, 2, 0, 0, 0, 0, 
    0, 0, 0, 0, 0, 0, 0, 2684354561, 1, 2147483648, 2147483649, 0, 2, 0, 
    2, 2, 0, 2, 0, 0, 0, 1, 0, 0, 0, 2, 2, 2, 0, 0, 0, 0, 65536, 196607, 
    4294901763, 327684, 458758, 589832, 720906, 851980, 4294901774, 4294967295, 
    65535, 4294967295, 4294967295, 4294967295, 4294901761, 4294967295, 4294967295, 
    4294934530, 4294967295, 2147680255, 262143, 2147811332, 4294967295, 
    4294967295, 458751, 4294967295, 458761, 589823, 524296, 524296, 4294967295, 
    4294967295, 4294934533, 4294967295, 4294967295, 4294901766, 655359, 
    4294901767, 524296, 524296, 2147614728, 4294967295, 2147876863, 4294967295, 
    4294967295, 458751, 4294967295, 524287, 589823, 524296, 524296, 4294967295, 
    4294967295, 4294967295, 4294967295, 4294967295, 4294901770, 4294967295, 
    4294967295, 4294967295, 4294967295, 4294967295, 720895, 4294967295, 
    4294967295, 4294967295, 786431, 4294967295, 4294967295, 2147680255, 
    4294967295, 4294967295, 4294934530, 851980, 4294967295, 4294967295, 
    4294967295, 4294901774, 4294967295, 4294967295, 4294934530, 4294967295, 
    2147680255, 1048575, 4294901776, 4294967295, 4294967295, 131071, 4294967295, 
    4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294901761, 
    4294934545, 4294967295, 4294967295, 4294934546, 4294967295, 4294967295, 
    4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 
    4294967295, 4294967295, 4294967295, 2147647507, 2147614724, 2147647490, 
    2147647490, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 
    4294967295, 2148794367, 294914, 2147647490, 2147647490, 2147647490, 
    4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 
    2147680255, 2147614724, 2147647490, 2147647490, 4294967295, 4294967295, 
    4294934533, 4294967295, 4294967295, 4294901766, 2148859903, 4294934530, 
    2147614728, 2147647490, 4294901768, 4294967295, 2147876863, 4294967295, 
    4294967295, 458751, 4294967295, 2147647508, 589823, 2147647490, 557058, 
    4294934530, 4294967295, 4294934533, 4294967295, 4294967295, 4294901766, 
    4294967295, 4294934530, 2147614728, 2147647490, 4294901768, 4294967295, 
    65535, 19, 0, 10, 0, 2, 20, 10, 10, 2, 2, 0, 1, 1, 1, 2, 1, 3, 1, 4, 
    1, 5, 1, 6, 1, 7, 1, 8, 1, 9, 1, 10, 1, 11, 1, 12, 1, 13, 1, 14, 1, 
    15, 1, 16, 1, 17, 1, 18, 1, 19, 1, 4294967295, 55, 0, 89, 1, 85, 2, 
    125, 3, 76, 4294967295, 60, 5, 89, 6, 85, 7, 125, 8, 76, 4294967295, 
    55, 0, 101, 1, 85, 2, 125, 3, 76, 4294967295, 60, 5, 101, 6, 85, 7, 
    125, 8, 76, 70, 1, 4, 0, 70, 2, 9, 0, 70, 1, 4, 0, 70, 2, 9, 0, 321, 
    5, 18, 13, 4294967295, 21, 100, 172, 18, 244, 280, 828, 0, 828, 0, 828, 
    0, 828, 2, 868, 22, 1044, 22, 1220, 4, 0, 0, 4294967295, 0, 0, 2, 1, 
    0, 0, 0, 0, 0, 0, 0, 0, 0, 2147483648, 2147483649, 0, 2, 0, 2, 2, 0, 
    0, 0, 0, 0, 0, 0, 0, 2, 2, 2, 0, 0, 65536, 196607, 4294901763, 327679, 
    393221, 524295, 655369, 786443, 4294967295, 4294967295, 4294967295, 
    4294967295, 4294901761, 4294967295, 4294967295, 4294934530, 4294967295, 
    2147680255, 262143, 2147811332, 4294967295, 4294967295, 4294967295, 
    2147942399, 458761, 589823, 524296, 524296, 4294967295, 4294967295, 
    4294934533, 4294967295, 4294967295, 4294967295, 622598, 4294901767, 
    524296, 524296, 2147614728, 4294967295, 2147876863, 4294967295, 4294967295, 
    4294967295, 2147942399, 524287, 589823, 524296, 524296, 4294967295, 
    4294967295, 4294967295, 4294967295, 4294967295, 4294901770, 4294967295, 
    4294967295, 4294934530, 4294967295, 2147680255, 786431, 4294901772, 
    4294967295, 4294967295, 917503, 4294967295, 4294967295, 2147680255, 
    4294967295, 4294967295, 4294934530, 983054, 4294967295, 4294967295, 
    4294967295, 4294901761, 4294967295, 4294967295, 4294967295, 4294967295, 
    4294967295, 131071, 4294967295, 4294967295, 4294967295, 4294967295, 
    4294967295, 2147647504, 2147614724, 2147647490, 2147647490, 4294967295, 
    4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 2148597759, 
    294914, 2147647490, 2147647490, 2147647490, 4294967295, 4294967295, 
    4294967295, 4294967295, 4294967295, 4294967295, 2147680255, 2147614724, 
    2147647490, 2147647490, 4294967295, 4294967295, 4294934533, 4294967295, 
    4294967295, 4294967295, 2148630534, 4294934530, 2147614728, 2147647490, 
    4294901768, 4294967295, 2147876863, 4294967295, 4294967295, 4294967295, 
    2147942399, 2147647505, 589823, 2147647490, 557058, 4294934530, 4294967295, 
    4294934533, 4294967295, 4294967295, 4294967295, 4294934534, 4294934530, 
    2147614728, 2147647490, 4294901768, 4294967295, 65535, 16, 0, 11, 0, 
    2, 17, 11, 11, 2, 2, 0, 1, 1, 1, 2, 1, 3, 1, 4, 1, 5, 1, 6, 1, 7, 1, 
    8, 1, 9, 1, 10, 1, 11, 1, 12, 1, 13, 1, 14, 1, 15, 1, 16, 1, 17, 1, 
    18, 1, 19, 1, 20, 1, 21, 1, 4294967295, 62, 0, 69, 1, 89, 2, 85, 3, 
    125, 4, 76, 4294967295, 67, 6, 89, 7, 85, 8, 125, 9, 76, 4294967295, 
    62, 0, 69, 1, 101, 2, 85, 3, 125, 4, 76, 4294967295, 67, 6, 101, 7, 
    85, 8, 125, 9, 76, 70, 1, 5, 0, 70, 2, 10, 0, 70, 1, 5, 0, 70, 2, 10, 
    0, 43, 6, 3, 1, 4294967295, 19, 100, 112, 3, 124, 132, 172, 0, 172, 
    0, 172, 0, 172, 0, 172, 0, 172, 0, 172, 0, 0, 2, 1, 2, 0, 0, 4294901760, 
    65535, 4294934529, 2147581953, 4294967295, 4294934529, 2147647489, 2147581953, 
    2147581953, 2147581953, 4294934529, 32769, 37, 8, 5, 1, 9, 7, 100, 120, 
    0, 120, 132, 148, 0, 148, 0, 148, 0, 148, 0, 148, 0, 148, 0, 148, 0, 
    0, 1, 4, 2, 3, 4294901760, 4294967295, 65535, 4294934529, 2147713026, 
    2147778564, 32770, 43, 4294967295, 3, 1, 4294967295, 19, 100, 112, 3, 
    124, 132, 172, 0, 172, 0, 172, 0, 172, 0, 172, 0, 172, 0, 172, 0, 0, 
    2, 1, 2, 0, 0, 4294901760, 65535, 4294934529, 2147581953, 4294967295, 
    4294934529, 4294934529, 2147581954, 2147647490, 2147647490, 4294934530, 
    32769, 43, 4294967295, 3, 1, 4294967295, 19, 100, 112, 3, 124, 132, 
    172, 0, 172, 0, 172, 0, 172, 0, 172, 0, 172, 0, 172, 0, 0, 2, 1, 2, 
    0, 0, 4294901760, 65535, 4294934529, 2147581953, 4294967295, 4294934529, 
    4294934529, 2147581954, 2147647489, 2147647490, 4294934529, 32769, 43, 
    4294967295, 3, 1, 4294967295, 19, 100, 112, 3, 124, 132, 172, 0, 172, 
    0, 172, 0, 172, 0, 172, 0, 172, 0, 172, 0, 0, 2, 1, 2, 0, 0, 4294901760, 
    65535, 4294934529, 2147581953, 4294967295, 4294934529, 4294934529, 2147581954, 
    2147647489, 2147581953, 4294934529, 32769, 43, 4294967295, 3, 1, 4294967295, 
    19, 100, 112, 3, 124, 132, 172, 0, 172, 0, 172, 0, 172, 0, 172, 0, 172, 
    0, 172, 0, 0, 2, 1, 2, 0, 0, 4294901760, 65535, 4294934529, 2147581953, 
    4294967295, 4294934529, 4294934529, 2147581954, 2147581953, 2147581953, 
    4294934529, 32769, 27, 4294967295, 1, 0, 0, 0, 100, 104, 0, 104, 108, 
    108, 0, 108, 0, 108, 0, 108, 0, 108, 0, 108, 0, 108, 0, 2, 65535, 61, 
    12, 6, 2, 4294967295, 21, 100, 124, 6, 148, 160, 244, 0, 244, 0, 244, 
    0, 244, 0, 244, 0, 244, 0, 244, 0, 0, 1, 3, 0, 2, 4, 0, 0, 0, 1, 0, 
    0, 4294901760, 131071, 4294967295, 4294967295, 4294967295, 4294967295, 
    4294934529, 4294967295, 4294967295, 4294967295, 4294967295, 2147680255, 
    262143, 2147581956, 2147614719, 4294934529, 2147614719, 2147614719, 
    2147581953, 2147581953, 2147581953, 2147581953, 2147581957, 4294967295
];