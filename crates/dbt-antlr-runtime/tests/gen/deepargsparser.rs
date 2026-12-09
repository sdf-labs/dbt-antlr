// Generated from DeepArgs.g4 by dbt-antlr 0.16
use dbt_antlr_runtime::prelude::*;
use dbt_antlr_runtime::atn::ParserATNSimulatorManager as ATNSimulatorManager;
dbt_antlr_runtime::check_version!("0","16");
pub const DeepArgs_T__0:i32=1; 
pub const DeepArgs_T__1:i32=2; 
pub const DeepArgs_T__2:i32=3; 
pub const DeepArgs_ID:i32=4; 
pub const DeepArgs_WS:i32=5;
pub const DeepArgs_EOF:i32=EOF;
pub const RULE_start:usize = 0; 
pub const RULE_nest:usize = 1; 
pub const RULE_expr:usize = 2;
pub const ruleNames: [&'static str; 3] = [
    "start", "nest", "expr"
];

pub const _LITERAL_NAMES: [Option<&'static str>;4] = [
	None, Some("'('"), Some("')'"), Some("'+'")
];
pub const _SYMBOLIC_NAMES: [Option<&'static str>;6]  = [
	None, None, None, None, Some("ID"), Some("WS")
];

static VOCABULARY: LazyLock<Box<dyn Vocabulary>> = LazyLock::new(|| Box::new(VocabularyImpl::new(_LITERAL_NAMES.iter(), _SYMBOLIC_NAMES.iter(), None)));

pub type BaseParserType<'input, 'arena, Input, TF> = BaseParser<'input, 'arena, DeepArgsParserExt<'input, 'arena>, DeepArgsParserNodeKind, Input, TF>;
pub fn parser_simulator_manager() -> &'static ATNSimulatorManager { &ATN_SIMULATOR_MANAGER }

pub struct DeepArgsParser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
	base: BaseParserType<'input, 'arena, Input, TF>,
    err_handler: ErrorStrategyDelegate<'input, 'arena, TF, BaseParserType<'input, 'arena, Input, TF>>,
}

impl<'input, 'arena, Input, TF> DeepArgsParser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    fn with_delegate(arena: &'arena Arena, input: Input, err_handler: ErrorStrategyDelegate<'input, 'arena, TF, BaseParserType<'input, 'arena, Input, TF>>) -> Self {
		Self {
			base: BaseParser::new_base_parser(
				arena, input,
				DeepArgsParserExt {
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
        L: ParseTreeListener<'arena, DeepArgsParserNodeKind, TF::Tok> + 'static,
    {
        let id = ListenerId::new(&listener);
        self.base.add_dyn_parse_listener(listener);
        id
    }
}
pub struct DeepArgsTreeWalker;
impl DeepArgsTreeWalker
{
    pub fn walk<'input, 'arena, Tok, L, T>(
        listener: Box<L>,
        tree: &'arena T,
    ) -> Result<Box<L>, ANTLRError>
    where
        'input: 'arena,
        L: ParseTreeListener<'arena, DeepArgsParserNodeKind, Tok> + 'static,
        T: NodeInner<'input, 'arena, DeepArgsParserNodeKind, Tok>,
        Tok: Token + 'input,
    {
        let listener_ptr = Box::into_raw(listener);
        let listener = unsafe { Box::from_raw(listener_ptr as *mut <DeepArgsParserNodeKind as NodeKindType<Tok>>::Listener) };
        let listener = ParseTreeWalker::walk(listener, tree.as_node())?;
        Ok(unsafe { Box::from_raw(Box::into_raw(listener) as *mut L) } )
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u16)]
pub enum DeepArgsParserNodeKind {
    Error = 0,
    Terminal = 1,
    StartContext = 2,
    NestContext = 3,
    ExprContext = 4,
}
pub type DeepArgsParserNode<'input, 'arena, Tok = CommonToken<'input>> = TreeNode<'input, 'arena, DeepArgsParserNodeKind, Tok>;

dbt_antlr_runtime::impl_deref! { parser => DeepArgsParser }
dbt_antlr_runtime::impl_node_kind! { DeepArgsParserNodeKind {
; StartContext(), NestContext(), ExprContext(), 
    }; 
}

pub struct DeepArgsParserExt<'input, 'arena> {
	_pd: PhantomData<(&'input str, &'arena ())>,
}

impl<'input, 'arena> DeepArgsParserExt<'input, 'arena> {
}

dbt_antlr_runtime::impl_parser_recog! { DeepArgsParserExt, DeepArgsParserNodeKind, "DeepArgs.g4"; sempred (DeepArgsParserNode<'input, 'arena, TF::Tok>, DeepArgsParser) { 2 => expr_sempred, } }

impl<'input, 'arena, Input, TF> DeepArgsParser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
	fn expr_sempred(_ctx: Option<&'arena ExprContext<'input, 'arena, TF::Tok>>, pred_index:i32, recog: &mut <Self as Deref>::Target) -> bool
	 {
		match pred_index {
	        0 => {
			recog.precpred(None, 2)
		    }
		    _ => true
		}
	}
}
//------------------- start ----------------
pub type StartContextAll<'input, 'arena, Tok = CommonToken<'input>> = StartContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { DeepArgsParserNodeKind, StartContext, StartContextExt, RULE_start }

pub trait StartContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    fn nest(&self) -> Option<&'arena NestContextAll<'input, 'arena, Tok>>;
    /// Retrieves first TerminalNode corresponding to token EOF
    /// Returns `None` if there is no child corresponding to token EOF
    fn EOF(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> StartContextAttrs<'input, 'arena, Tok> for StartContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    fn nest(&self) -> Option<&'arena NestContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    /// Retrieves first TerminalNode corresponding to token EOF
    /// Returns `None` if there is no child corresponding to token EOF
    fn EOF(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(DeepArgs_EOF, 0)
    }
}

impl<'input, 'arena, Input, TF> DeepArgsParser<'input, 'arena, Input, TF>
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
        dbt_antlr_runtime::check_thread_stack!(self._start(_invoking_state));
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, StartContext<TF::Tok>, RULE_start, |_parentctx| StartContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena StartContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		/*------- Outer Most Alt 1 -------*/
		{
		recog._nest(6, 0, String::from("top"))?;
		recog.base.match_token(DeepArgs_EOF, 7, &mut recog.err_handler)?;
		}
		})
	}
}
//------------------- nest ----------------
pub type NestContextAll<'input, 'arena, Tok = CommonToken<'input>> = NestContext<'input, 'arena, Tok>;

pub type NestContext<'input, 'arena, Tok = CommonToken<'input>> = BaseParserRuleContext<'input, 'arena, NestContextExt<'input, 'arena, Tok>, DeepArgsParserNodeKind, Tok>;
#[derive(Debug)]
pub struct NestContextExt<'input: 'arena, 'arena, Tok: Token + 'input = CommonToken<'input>> {
	pub depth: i32,
	pub label: String,
    ph: PhantomData<(&'arena (), &'input Tok)>,
}

dbt_antlr_runtime::impl_ctx! { @plain DeepArgsParserNodeKind::NestContext, NestContextExt, RULE_nest }

impl<'input: 'arena, 'arena, Tok: Token + 'input> NestContextExt<'input, 'arena, Tok>{
	fn create(arena: &'arena Arena, parent: Option<&'arena DeepArgsParserNode<'input, 'arena, Tok>>, invoking_state: i32, depth: i32, label: String) -> Result<&'arena mut DeepArgsParserNode<'input, 'arena, Tok>, ANTLRError>
    {
		let mut _init_depth = 0;
		let mut _init_label = String::new();

		 _init_depth = depth;
		 _init_label = label;

        BaseParserRuleContext::create(arena, parent, invoking_state, NestContextExt {
				depth: _init_depth, label: _init_label, 
				ph: PhantomData
			}
		)
	}
}
pub trait NestContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    fn get_depth(&self) -> &i32; 
    fn get_label(&self) -> &String; 
    fn set_depth(&mut self,attr: i32); 
    fn set_label(&mut self,attr: String); 
    fn nest(&self) -> Option<&'arena NestContextAll<'input, 'arena, Tok>>;
    fn expr(&self) -> Option<&'arena ExprContextAll<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> NestContextAttrs<'input, 'arena, Tok> for NestContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    fn get_depth(&self) -> &i32 { &self.deref().depth }  
    fn get_label(&self) -> &String { &self.deref().label }  
    fn set_depth(&mut self,attr: i32) { self.deref_mut().depth = attr; }  
    fn set_label(&mut self,attr: String) { self.deref_mut().label = attr; }  
    fn nest(&self) -> Option<&'arena NestContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    fn expr(&self) -> Option<&'arena ExprContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
}

impl<'input, 'arena, Input, TF> DeepArgsParser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn nest(&mut self,depth: i32,label: String) -> Result<&'arena NestContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._nest(-1, depth, label)
	}

	fn _nest(&mut self, _invoking_state: i32, depth: i32, label: String) -> Result<&'arena NestContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::check_thread_stack!(self._nest(_invoking_state, depth, label));
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, NestContext<TF::Tok>, RULE_nest, |_parentctx| NestContextExt::create(recog.get_arena(), _parentctx, _invoking_state, depth, label); {
        let _local_ctx_fn = |recog: &Self| -> &'arena NestContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		recog.err_handler.sync(&mut recog.base, 14)?;
		match recog.base.input.la(1) {
		    DeepArgs_T__0  => {
		        /*------- Outer Most Alt 1 -------*/
		        {
		        recog.base.match_token(DeepArgs_T__0, 9, &mut recog.err_handler)?;
		        recog._nest(10, *recog.ctx().unwrap().as_rule_context::<NestContext<TF::Tok>>().unwrap().get_depth() + 1, (*recog.ctx().unwrap().as_rule_context::<NestContext<TF::Tok>>().unwrap().get_label()).clone())?;
		        recog.base.match_token(DeepArgs_T__1, 11, &mut recog.err_handler)?;
		        }}
		    DeepArgs_ID  => {
		        /*------- Outer Most Alt 2 -------*/
		        {
		        recog.expr_rec(0, 13)?;
		        }}
			_ => Err(ANTLRError::no_alt(&mut recog.base, 14))?
		}
		})
	}
}
//------------------- expr ----------------
pub type ExprContextAll<'input, 'arena, Tok = CommonToken<'input>> = ExprContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { DeepArgsParserNodeKind, ExprContext, ExprContextExt, RULE_expr }

pub trait ExprContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    /// Retrieves first TerminalNode corresponding to token ID
    /// Returns `None` if there is no child corresponding to token ID
    fn ID(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    fn expr_all(&self) -> Vec<&'arena ExprContextAll<'input, 'arena, Tok>>;
    fn expr(&self, i: usize) -> Option<&'arena ExprContextAll<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> ExprContextAttrs<'input, 'arena, Tok> for ExprContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    /// Retrieves first TerminalNode corresponding to token ID
    /// Returns `None` if there is no child corresponding to token ID
    fn ID(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(DeepArgs_ID, 0)
    }
    fn expr_all(&self) -> Vec<&'arena ExprContextAll<'input, 'arena, Tok>> {
        self.children_of_type().collect()
    }
    fn expr(&self, i: usize) -> Option<&'arena ExprContextAll<'input, 'arena, Tok>> {
        self.child_of_type(i)
    }
}

impl<'input, 'arena, Input, TF> DeepArgsParser<'input, 'arena, Input, TF>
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
        dbt_antlr_runtime::parse_rule!(rec recog = self, _parentctx, ExprContext<TF::Tok>, RULE_expr, |_parentctx| ExprContextExt::create(recog.get_arena(), _parentctx, _parentState); _p; {
        let _local_ctx_fn = |recog: &Self| -> &'arena ExprContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let _startState = 4;
        let mut _alt: i32;
		/*------- Outer Most Alt 1 -------*/
		{
		{
		recog.base.match_token(DeepArgs_ID, 17, &mut recog.err_handler)?;
		}
		let tmp = recog.input.lt(-1);
		recog.base.with_mut_ctx(|ctx| { ctx.set_stop(tmp.map(|t| t as _)); });
		recog.err_handler.sync(&mut recog.base, 24)?;
		_alt = recog.get_interpreter().adaptive_predict(1, 24, &mut recog.base)?;
		while { _alt!=2 && _alt!=INVALID_ALT } {
			if _alt==1 {
				recog.trigger_exit_rule_event()?;
				{
				{
				/*recRuleAltStartAction*/
				let tmp = ExprContextExt::create(recog.get_arena(), _parentctx, _parentState)?;
				let _prevctx = recog.push_new_recursion_context(tmp.into(), _startState, RULE_expr)?;

				if !({recog.precpred(None, 2)}) {
					Err(ANTLRError::failed_predicate(&mut recog.base, 19, Some("recog.precpred(None, 2)".to_owned()), None))?;
				}
				recog.base.match_token(DeepArgs_T__2, 20, &mut recog.err_handler)?;
				recog.expr_rec(3, 21)?;
				}
				} 
			}
			recog.err_handler.sync(&mut recog.base, 26)?;
			_alt = recog.get_interpreter().adaptive_predict(1, 26, &mut recog.base)?;
		}
		}
		})
	}
}

static ATN_SIMULATOR_MANAGER: LazyLock<ATNSimulatorManager> = LazyLock::new(|| ATNSimulatorManager::new(&_ATN));
static _ATN: LazyLock<ATN> = LazyLock::new(|| {
    PackedATNDeserializer::new()
        .deserialize(&_serializedATN)
        .expect("invalid packed parser ATN")
});
static _serializedATN: [u32; 363] = [
    1346458702, 3, 16909060, 29, 5, 28, 26, 0, 0, 2, 3, 29, 196, 225, 130, 
    355, 0, 355, 0, 355, 2, 357, 3, 360, 3, 363, 0, 355, 0, 2, 0, 8, 0, 
    1, 4294967295, 4294967295, 7, 0, 16, 1, 0, 4294967295, 4294967295, 2, 
    1, 8, 1, 1, 4294967295, 4294967295, 7, 1, 16, 2, 0, 4294967295, 4294967295, 
    2, 2, 12, 2, 1, 4294967295, 4294967295, 7, 2, 16, 3, 0, 4294967295, 
    4294967295, 1, 0, 8, 3, 1, 4294967295, 4294967295, 1, 0, 32, 4, 1, 4294967295, 
    4294967295, 1, 0, 8, 5, 1, 4294967295, 4294967295, 1, 1, 32, 6, 1, 4294967295, 
    4294967295, 1, 1, 8, 7, 1, 4294967295, 4294967295, 1, 1, 32, 8, 1, 4294967295, 
    4294967295, 1, 1, 8, 9, 1, 4294967295, 4294967295, 1, 1, 8, 10, 1, 4294967295, 
    4294967295, 3, 1, 8, 11, 2, 15, 4294967295, 8, 1, 8, 13, 1, 4294967295, 
    4294967295, 1, 2, 72, 14, 1, 4294967295, 4294967295, 1, 2, 32, 15, 1, 
    4294967295, 4294967295, 1, 2, 8, 16, 1, 4294967295, 4294967295, 1, 2, 
    72, 17, 1, 4294967295, 4294967295, 1, 2, 32, 18, 1, 4294967295, 4294967295, 
    1, 2, 8, 19, 1, 4294967295, 4294967295, 5, 2, 8, 20, 1, 23, 4294967295, 
    8, 2, 8, 21, 1, 4294967295, 4294967295, 10, 2, 10, 22, 2, 4294967295, 
    4294967295, 12, 2, 8, 24, 1, 4294967295, 26, 9, 2, 8, 25, 1, 4294967295, 
    4294967295, 1, 2, 0, 26, 0, 4294967295, 4294967295, 1, 6, 0, 0, 0, 1, 
    14, 0, 0, 0, 1, 16, 0, 0, 0, 3, 2, 1, 7, 0, 5, 8, 4294967295, 0, 0, 
    1, 1, 0, 0, 0, 5, 10, 1, 0, 0, 3, 2, 1, 11, 0, 5, 12, 2, 0, 0, 1, 15, 
    0, 0, 0, 3, 4, 2, 15, 0, 1, 9, 0, 0, 0, 1, 13, 0, 0, 0, 1, 3, 0, 0, 
    0, 6, 17, 2, 4294967295, 0, 5, 18, 4, 0, 0, 1, 24, 0, 0, 0, 10, 20, 
    2, 0, 0, 5, 21, 3, 0, 0, 3, 4, 2, 23, 3, 1, 19, 0, 0, 0, 1, 26, 0, 0, 
    0, 1, 22, 0, 0, 0, 1, 25, 0, 0, 0, 1, 5, 0, 0, 0, 1, 24, 0, 0, 0, 14, 
    24, 0, 2, 4, 1, 3, 5
];