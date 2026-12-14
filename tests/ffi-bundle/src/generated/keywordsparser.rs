// Generated from KeywordsParser.g4 by dbt-antlr 0.17
use dbt_antlr_runtime::prelude::*;
use dbt_antlr_runtime::atn::ParserATNSimulatorManager as ATNSimulatorManager;
dbt_antlr_runtime::check_version!("0","17");
pub const KeywordsParser_CLASS:i32=1; 
pub const KeywordsParser_LAMBDA:i32=2; 
pub const KeywordsParser_BOOM:i32=3; 
pub const KeywordsParser_ID:i32=4; 
pub const KeywordsParser_WS:i32=5; 
pub const KeywordsParser_COMMENT:i32=6; 
pub const KeywordsParser_DIRECTIVE:i32=7; 
pub const KeywordsParser_CRASH:i32=8; 
pub const KeywordsParser_OPEN:i32=9; 
pub const KeywordsParser_CLOSE:i32=10; 
pub const KeywordsParser_ESCAPE:i32=11; 
pub const KeywordsParser_TEXT:i32=12; 
pub const KeywordsParser_END:i32=13;
pub const KeywordsParser_EOF:i32=EOF;
pub const RULE_from:usize = 0; 
pub const RULE_statement:usize = 1; 
pub const RULE_class:usize = 2; 
pub const RULE_lambda:usize = 3; 
pub const RULE_nested:usize = 4; 
pub const RULE_boom:usize = 5;
pub const ruleNames: [&'static str; 6] = [
    "from", "statement", "class", "lambda", "nested", "boom"
];

pub const _LITERAL_NAMES: [Option<&'static str>;14] = [
	None, Some("'class'"), Some("'lambda'"), Some("'boom'"), None, None, None, 
	None, Some("'!'"), None, None, None, None, Some("'end'")
];
pub const _SYMBOLIC_NAMES: [Option<&'static str>;14]  = [
	None, Some("CLASS"), Some("LAMBDA"), Some("BOOM"), Some("ID"), Some("WS"), 
	Some("COMMENT"), Some("DIRECTIVE"), Some("CRASH"), Some("OPEN"), Some("CLOSE"), 
	Some("ESCAPE"), Some("TEXT"), Some("END")
];

static VOCABULARY: LazyLock<Box<dyn Vocabulary>> = LazyLock::new(|| Box::new(VocabularyImpl::new(_LITERAL_NAMES.iter(), _SYMBOLIC_NAMES.iter(), None)));

pub type BaseParserType<'input, 'arena, Input, TF> = BaseParser<'input, 'arena, KeywordsParserExt<'input, 'arena>, KeywordsParserNodeKind, Input, TF>;
pub fn parser_simulator_manager() -> &'static ATNSimulatorManager { &ATN_SIMULATOR_MANAGER }

pub struct KeywordsParser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
	base: BaseParserType<'input, 'arena, Input, TF>,
    err_handler: ErrorStrategyDelegate<'input, 'arena, TF, BaseParserType<'input, 'arena, Input, TF>>,
}

impl<'input, 'arena, Input, TF> KeywordsParser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    fn with_delegate(arena: &'arena Arena, input: Input, err_handler: ErrorStrategyDelegate<'input, 'arena, TF, BaseParserType<'input, 'arena, Input, TF>>) -> Self {
		Self {
			base: BaseParser::new_base_parser(
				arena, input,
				KeywordsParserExt {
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
        L: ParseTreeListener<'arena, KeywordsParserNodeKind, TF::Tok> + 'static,
    {
        let id = ListenerId::new(&listener);
        self.base.add_dyn_parse_listener(listener);
        id
    }
}
pub struct KeywordsParserTreeWalker;
impl KeywordsParserTreeWalker
{
    pub fn walk<'input, 'arena, Tok, L, T>(
        listener: Box<L>,
        tree: &'arena T,
    ) -> Result<Box<L>, ANTLRError>
    where
        'input: 'arena,
        L: ParseTreeListener<'arena, KeywordsParserNodeKind, Tok> + 'static,
        T: NodeInner<'input, 'arena, KeywordsParserNodeKind, Tok>,
        Tok: Token + 'input,
    {
        let listener_ptr = Box::into_raw(listener);
        let listener = unsafe { Box::from_raw(listener_ptr as *mut <KeywordsParserNodeKind as NodeKindType<Tok>>::Listener) };
        let listener = ParseTreeWalker::walk(listener, tree.as_node())?;
        Ok(unsafe { Box::from_raw(Box::into_raw(listener) as *mut L) } )
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u16)]
pub enum KeywordsParserNodeKind {
    Error = 0,
    Terminal = 1,
    FromContext = 2,
    StatementContext = 3,
    ClassContext = 4,
    LambdaContext = 5,
    NestedContext = 6,
    BoomContext = 7,
}
pub type KeywordsParserNode<'input, 'arena, Tok = CommonToken<'input>> = TreeNode<'input, 'arena, KeywordsParserNodeKind, Tok>;

dbt_antlr_runtime::impl_deref! { parser => KeywordsParser }
dbt_antlr_runtime::impl_node_kind! { KeywordsParserNodeKind {
; FromContext(), StatementContext(), ClassContext(), LambdaContext(), NestedContext(), BoomContext(), 
    }; 
}

pub struct KeywordsParserExt<'input, 'arena> {
	_pd: PhantomData<(&'input str, &'arena ())>,
}

impl<'input, 'arena> KeywordsParserExt<'input, 'arena> {
}

dbt_antlr_runtime::impl_parser_recog! { KeywordsParserExt, KeywordsParserNodeKind, "KeywordsParser.g4" }

//------------------- from ----------------
pub type FromContextAll<'input, 'arena, Tok = CommonToken<'input>> = FromContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { KeywordsParserNodeKind, FromContext, FromContextExt, RULE_from }

pub trait FromContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    /// Retrieves first TerminalNode corresponding to token EOF
    /// Returns `None` if there is no child corresponding to token EOF
    fn EOF(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    fn statement_all(&self) -> Vec<&'arena StatementContextAll<'input, 'arena, Tok>>;
    fn statement(&self, i: usize) -> Option<&'arena StatementContextAll<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> FromContextAttrs<'input, 'arena, Tok> for FromContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    /// Retrieves first TerminalNode corresponding to token EOF
    /// Returns `None` if there is no child corresponding to token EOF
    fn EOF(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(KeywordsParser_EOF, 0)
    }
    fn statement_all(&self) -> Vec<&'arena StatementContextAll<'input, 'arena, Tok>> {
        self.children_of_type().collect()
    }
    fn statement(&self, i: usize) -> Option<&'arena StatementContextAll<'input, 'arena, Tok>> {
        self.child_of_type(i)
    }
}

impl<'input, 'arena, Input, TF> KeywordsParser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn from(&mut self,) -> Result<&'arena FromContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._from(-1)
	}

	fn _from(&mut self, _invoking_state: i32) -> Result<&'arena FromContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| FromContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena FromContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		/*------- Outer Most Alt 1 -------*/
		{
		_la = recog.base.input.la(1);
		while !((((_la) & !0x3f) == 0 && ((1u64 << _la) & 14) != 0)) && !(_la==KeywordsParser_EOF) && recog.err_handler.sync(&mut recog.base, 15)? {
			_la = recog.base.input.la(1);
		}
		while (((_la) & !0x3f) == 0 && ((1u64 << _la) & 14) != 0) {
			{
			{
			recog._statement(12)?;
			}
			}
			_la = recog.base.input.la(1);
			while !((((_la) & !0x3f) == 0 && ((1u64 << _la) & 14) != 0)) && !(_la==KeywordsParser_EOF) && recog.err_handler.sync(&mut recog.base, 17)? {
				_la = recog.base.input.la(1);
			}
		}
		recog.base.match_token(KeywordsParser_EOF, 18, &mut recog.err_handler)?;
		}
		})
	}
}
//------------------- statement ----------------
pub type StatementContextAll<'input, 'arena, Tok = CommonToken<'input>> = StatementContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { KeywordsParserNodeKind, StatementContext, StatementContextExt, RULE_statement }

pub trait StatementContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    fn class(&self) -> Option<&'arena ClassContextAll<'input, 'arena, Tok>>;
    fn lambda(&self) -> Option<&'arena LambdaContextAll<'input, 'arena, Tok>>;
    fn boom(&self) -> Option<&'arena BoomContextAll<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> StatementContextAttrs<'input, 'arena, Tok> for StatementContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    fn class(&self) -> Option<&'arena ClassContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    fn lambda(&self) -> Option<&'arena LambdaContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    fn boom(&self) -> Option<&'arena BoomContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
}

impl<'input, 'arena, Input, TF> KeywordsParser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn statement(&mut self,) -> Result<&'arena StatementContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._statement(-1)
	}

	fn _statement(&mut self, _invoking_state: i32) -> Result<&'arena StatementContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| StatementContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena StatementContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		loop {
		match recog.base.input.la(1) {
		    KeywordsParser_CLASS  => {
		        /*------- Outer Most Alt 1 -------*/
		        {
		        recog._class(20)?;
		        }}
		    KeywordsParser_LAMBDA  => {
		        /*------- Outer Most Alt 2 -------*/
		        {
		        recog._lambda(21)?;
		        }}
		    KeywordsParser_BOOM  => {
		        /*------- Outer Most Alt 3 -------*/
		        {
		        recog._boom(22)?;
		        }}
			_ => {
				recog.base.sync_or_no_alt(23, &mut recog.err_handler)?;
				continue
			}
		}
		break
		}
		})
	}
}
//------------------- class ----------------
pub type ClassContextAll<'input, 'arena, Tok = CommonToken<'input>> = ClassContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { KeywordsParserNodeKind, ClassContext, ClassContextExt, RULE_class }

pub trait ClassContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    /// Retrieves first TerminalNode corresponding to token CLASS
    /// Returns `None` if there is no child corresponding to token CLASS
    fn CLASS(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    /// Retrieves all `TerminalNode`s corresponding to token ID in current rule
    fn ID_all(&self) -> Vec<&'arena TerminalNode<'input, 'arena, Tok>>;
    /// Retrieves 'i'th TerminalNode corresponding to token ID, starting from 0.
    /// Returns `None` if number of children corresponding to token ID is less than or equal to `i`.
    fn ID(&self, i: usize) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> ClassContextAttrs<'input, 'arena, Tok> for ClassContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    /// Retrieves first TerminalNode corresponding to token CLASS
    /// Returns `None` if there is no child corresponding to token CLASS
    fn CLASS(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(KeywordsParser_CLASS, 0)
    }
    /// Retrieves all `TerminalNode`s corresponding to token ID in current rule
    fn ID_all(&self) -> Vec<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.tokens_of_type(KeywordsParser_ID).collect()
    }
    /// Retrieves 'i'th TerminalNode corresponding to token ID, starting from 0.
    /// Returns `None` if number of children corresponding to token ID is less than or equal to `i`.
    fn ID(&self, i: usize) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(KeywordsParser_ID, i)
    }
}

impl<'input, 'arena, Input, TF> KeywordsParser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn class(&mut self,) -> Result<&'arena ClassContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._class(-1)
	}

	fn _class(&mut self, _invoking_state: i32) -> Result<&'arena ClassContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| ClassContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena ClassContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		/*------- Outer Most Alt 1 -------*/
		{
		recog.base.match_token(KeywordsParser_CLASS, 25, &mut recog.err_handler)?;
		_la = recog.base.input.la(1);
		while !(_la==KeywordsParser_ID) && recog.err_handler.sync(&mut recog.base, 27)? {
			_la = recog.base.input.la(1);
		}
		loop {
			{
			{
			recog.base.match_token(KeywordsParser_ID, 26, &mut recog.err_handler)?;
			}
			}
			_la = recog.base.input.la(1);
			if !(_la==KeywordsParser_ID) {break}
		}
		}
		})
	}
}
//------------------- lambda ----------------
pub type LambdaContextAll<'input, 'arena, Tok = CommonToken<'input>> = LambdaContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { KeywordsParserNodeKind, LambdaContext, LambdaContextExt, RULE_lambda }

pub trait LambdaContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    /// Retrieves first TerminalNode corresponding to token LAMBDA
    /// Returns `None` if there is no child corresponding to token LAMBDA
    fn LAMBDA(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    fn nested(&self) -> Option<&'arena NestedContextAll<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> LambdaContextAttrs<'input, 'arena, Tok> for LambdaContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    /// Retrieves first TerminalNode corresponding to token LAMBDA
    /// Returns `None` if there is no child corresponding to token LAMBDA
    fn LAMBDA(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(KeywordsParser_LAMBDA, 0)
    }
    fn nested(&self) -> Option<&'arena NestedContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
}

impl<'input, 'arena, Input, TF> KeywordsParser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn lambda(&mut self,) -> Result<&'arena LambdaContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._lambda(-1)
	}

	fn _lambda(&mut self, _invoking_state: i32) -> Result<&'arena LambdaContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::check_thread_stack!(self._lambda(_invoking_state));
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| LambdaContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena LambdaContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		/*------- Outer Most Alt 1 -------*/
		{
		recog.base.match_token(KeywordsParser_LAMBDA, 31, &mut recog.err_handler)?;
		recog._nested(32, 2)?;
		}
		})
	}
}
//------------------- nested ----------------
pub type NestedContextAll<'input, 'arena, Tok = CommonToken<'input>> = NestedContext<'input, 'arena, Tok>;

pub type NestedContext<'input, 'arena, Tok = CommonToken<'input>> = BaseParserRuleContext<'input, 'arena, NestedContextExt<'input, 'arena, Tok>, KeywordsParserNodeKind, Tok>;
#[derive(Debug)]
pub struct NestedContextExt<'input: 'arena, 'arena, Tok: Token + 'input = CommonToken<'input>> {
	pub depth: i32,
    ph: PhantomData<(&'arena (), &'input Tok)>,
}

dbt_antlr_runtime::impl_ctx! { @plain KeywordsParserNodeKind::NestedContext, NestedContextExt, RULE_nested }

impl<'input: 'arena, 'arena, Tok: Token + 'input> NestedContextExt<'input, 'arena, Tok>{
	fn create(arena: &'arena Arena, parent: Option<&'arena KeywordsParserNode<'input, 'arena, Tok>>, invoking_state: i32, depth: i32) -> Result<&'arena mut KeywordsParserNode<'input, 'arena, Tok>, ANTLRError>
    {
		let mut _init_depth = 0;

		 _init_depth = depth;

        BaseParserRuleContext::create(arena, parent, invoking_state, NestedContextExt {
				depth: _init_depth, 
				ph: PhantomData
			}
		)
	}
}
pub trait NestedContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    fn get_depth(&self) -> &i32; 
    fn set_depth(&mut self,attr: i32); 
    /// Retrieves first TerminalNode corresponding to token ID
    /// Returns `None` if there is no child corresponding to token ID
    fn ID(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> NestedContextAttrs<'input, 'arena, Tok> for NestedContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    fn get_depth(&self) -> &i32 { &self.deref().depth }  
    fn set_depth(&mut self,attr: i32) { self.deref_mut().depth = attr; }  
    /// Retrieves first TerminalNode corresponding to token ID
    /// Returns `None` if there is no child corresponding to token ID
    fn ID(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(KeywordsParser_ID, 0)
    }
}

impl<'input, 'arena, Input, TF> KeywordsParser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn nested(&mut self,depth: i32) -> Result<&'arena NestedContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._nested(-1, depth)
	}

	fn _nested(&mut self, _invoking_state: i32, depth: i32) -> Result<&'arena NestedContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| NestedContextExt::create(recog.get_arena(), _parentctx, _invoking_state, depth); {
        let _local_ctx_fn = |recog: &Self| -> &'arena NestedContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		/*------- Outer Most Alt 1 -------*/
		{
		recog.base.match_token(KeywordsParser_ID, 34, &mut recog.err_handler)?;
		}
		})
	}
}
//------------------- boom ----------------
pub type BoomContextAll<'input, 'arena, Tok = CommonToken<'input>> = BoomContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { KeywordsParserNodeKind, BoomContext, BoomContextExt, RULE_boom }

pub trait BoomContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    /// Retrieves first TerminalNode corresponding to token BOOM
    /// Returns `None` if there is no child corresponding to token BOOM
    fn BOOM(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> BoomContextAttrs<'input, 'arena, Tok> for BoomContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    /// Retrieves first TerminalNode corresponding to token BOOM
    /// Returns `None` if there is no child corresponding to token BOOM
    fn BOOM(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(KeywordsParser_BOOM, 0)
    }
}

impl<'input, 'arena, Input, TF> KeywordsParser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn boom(&mut self,) -> Result<&'arena BoomContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._boom(-1)
	}

	fn _boom(&mut self, _invoking_state: i32) -> Result<&'arena BoomContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::check_thread_stack!(self._boom(_invoking_state));
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| BoomContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena BoomContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		/*------- Outer Most Alt 1 -------*/
		{
		recog.base.match_token(KeywordsParser_BOOM, 36, &mut recog.err_handler)?;
		 panic!("boom"); 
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
static _serializedATN: &[u8] = b"\
    ATN\x01\x01\x1a(\x06\0\x03\0\x04\x04\x04\x04\x04\x02\x01\x1e\x07\"\
    \x02\x01*\x07\"\x02\x01*\x07\"\x02\x012\x07\"\x02\x014\x07\"\x02\x01\
    4\x07!\t\x03\x01\x04\x05\x02\x01\x01\x08\x01\x06J\x02\x01\x03\x11\
    \x0c\x02\x01\x04\t\x01\x03\x01\x15\x01\x01\x01#!\x02\x03\x02\x08\x01\
    \x03\x03\x06\x01\x03\x05\x04C\x02\x03\x01\x05\x01\x03\x01\x01\x08\
    \x01)!\x02\x05\x04\x02\x01\x05\x04\x08\x04\x02\x01\x01\x08\x11K\x02\
    \x01\x03\x11\x0c\x01\x011!\x02\x15\x04\x01\x13\x04\x01\x013!\x02\x15\
    \x08\x01\x013!\x02\x15\x06\x01\x16\n\x01\x01\x015A\0\x1e\x10\x0c";