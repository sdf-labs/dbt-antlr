// Generated from FuzzExpr.g4 by dbt-antlr 0.17
use dbt_antlr_runtime::prelude::*;
use dbt_antlr_runtime::atn::ParserATNSimulatorManager as ATNSimulatorManager;
dbt_antlr_runtime::check_version!("0","17");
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
		match recog.base.adaptive_predict_sync(3, 52, &mut recog.err_handler)? {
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
		match recog.base.adaptive_predict_sync(4, 59, &mut recog.err_handler)? {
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
		match recog.base.adaptive_predict_sync(5, 66, &mut recog.err_handler)? {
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
		_alt = recog.get_interpreter().adaptive_predict(6, 77, &mut recog.base)?;
		while { _alt!=2 && _alt!=INVALID_ALT } {
			if _alt==1 {
				{
				{
				recog.base.match_token(FuzzExpr_T__7, 73, &mut recog.err_handler)?;
				recog._name(74)?;
				}
				} 
			}
			_alt = recog.get_interpreter().adaptive_predict(6, 79, &mut recog.base)?;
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
		_alt = recog.get_interpreter().adaptive_predict(9, 102, &mut recog.base)?;
		while { _alt!=2 && _alt!=INVALID_ALT } {
			if _alt==1 {
				recog.trigger_exit_rule_event()?;
				{
				match recog.base.adaptive_predict_sync(8, 100, &mut recog.err_handler)? {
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
			_alt = recog.get_interpreter().adaptive_predict(9, 104, &mut recog.base)?;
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
		match recog.base.adaptive_predict_sync(12, 124, &mut recog.err_handler)? {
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

static ATN_SIMULATOR_MANAGER: LazyLock<ATNSimulatorManager> = LazyLock::new(|| ATNSimulatorManager::new(&_ATN));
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
    \x20\x04\x20\x06\x06";