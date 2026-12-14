// Generated from LabelKinds.g4 by dbt-antlr 0.17
use dbt_antlr_runtime::prelude::*;
use dbt_antlr_runtime::atn::ParserATNSimulatorManager as ATNSimulatorManager;
dbt_antlr_runtime::check_version!("0","17");
pub const LabelKinds_T__0:i32=1; 
pub const LabelKinds_T__1:i32=2; 
pub const LabelKinds_T__2:i32=3; 
pub const LabelKinds_T__3:i32=4; 
pub const LabelKinds_T__4:i32=5; 
pub const LabelKinds_T__5:i32=6; 
pub const LabelKinds_T__6:i32=7; 
pub const LabelKinds_T__7:i32=8; 
pub const LabelKinds_T__8:i32=9; 
pub const LabelKinds_T__9:i32=10; 
pub const LabelKinds_T__10:i32=11; 
pub const LabelKinds_T__11:i32=12; 
pub const LabelKinds_T__12:i32=13; 
pub const LabelKinds_T__13:i32=14; 
pub const LabelKinds_T__14:i32=15; 
pub const LabelKinds_ID:i32=16; 
pub const LabelKinds_INT:i32=17; 
pub const LabelKinds_WS:i32=18;
pub const LabelKinds_EOF:i32=EOF;
pub const RULE_file:usize = 0; 
pub const RULE_item:usize = 1; 
pub const RULE_expr:usize = 2; 
pub const RULE_atom:usize = 3; 
pub const RULE_typeRef:usize = 4; 
pub const RULE_call:usize = 5; 
pub const RULE_property:usize = 6; 
pub const RULE_wildcards:usize = 7;
pub const ruleNames: [&'static str; 8] = [
    "file", "item", "expr", "atom", "typeRef", "call", "property", "wildcards"
];

pub const _LITERAL_NAMES: [Option<&'static str>;16] = [
	None, Some("';'"), Some("'='"), Some("','"), Some("':'"), Some("'+'"), 
	Some("'-'"), Some("'!'"), Some("'call'"), Some("'opt'"), Some("'?'"), Some("'%'"), 
	Some("'*'"), Some("'('"), Some("')'"), Some("'@'")
];
pub const _SYMBOLIC_NAMES: [Option<&'static str>;19]  = [
	None, None, None, None, None, None, None, None, None, None, None, None, 
	None, None, None, None, Some("ID"), Some("INT"), Some("WS")
];

static VOCABULARY: LazyLock<Box<dyn Vocabulary>> = LazyLock::new(|| Box::new(VocabularyImpl::new(_LITERAL_NAMES.iter(), _SYMBOLIC_NAMES.iter(), None)));

pub type BaseParserType<'input, 'arena, Input, TF> = BaseParser<'input, 'arena, LabelKindsParserExt<'input, 'arena>, LabelKindsParserNodeKind, Input, TF>;
pub fn parser_simulator_manager() -> &'static ATNSimulatorManager { &ATN_SIMULATOR_MANAGER }

pub struct LabelKindsParser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
	base: BaseParserType<'input, 'arena, Input, TF>,
    err_handler: ErrorStrategyDelegate<'input, 'arena, TF, BaseParserType<'input, 'arena, Input, TF>>,
}

impl<'input, 'arena, Input, TF> LabelKindsParser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    fn with_delegate(arena: &'arena Arena, input: Input, err_handler: ErrorStrategyDelegate<'input, 'arena, TF, BaseParserType<'input, 'arena, Input, TF>>) -> Self {
		Self {
			base: BaseParser::new_base_parser(
				arena, input,
				LabelKindsParserExt {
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
        L: ParseTreeListener<'arena, LabelKindsParserNodeKind, TF::Tok> + 'static,
    {
        let id = ListenerId::new(&listener);
        self.base.add_dyn_parse_listener(listener);
        id
    }
}
pub struct LabelKindsTreeWalker;
impl LabelKindsTreeWalker
{
    pub fn walk<'input, 'arena, Tok, L, T>(
        listener: Box<L>,
        tree: &'arena T,
    ) -> Result<Box<L>, ANTLRError>
    where
        'input: 'arena,
        L: ParseTreeListener<'arena, LabelKindsParserNodeKind, Tok> + 'static,
        T: NodeInner<'input, 'arena, LabelKindsParserNodeKind, Tok>,
        Tok: Token + 'input,
    {
        let listener_ptr = Box::into_raw(listener);
        let listener = unsafe { Box::from_raw(listener_ptr as *mut <LabelKindsParserNodeKind as NodeKindType<Tok>>::Listener) };
        let listener = ParseTreeWalker::walk(listener, tree.as_node())?;
        Ok(unsafe { Box::from_raw(Box::into_raw(listener) as *mut L) } )
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u16)]
pub enum LabelKindsParserNodeKind {
    Error = 0,
    Terminal = 1,
    FileContext = 2,
    ItemContext = 3,
    ExprContext = 4,
    AtomContext = 5,
    TypeRefContext = 6,
    CallContext = 7,
    PropertyContext = 8,
    WildcardsContext = 9,
}
pub type LabelKindsParserNode<'input, 'arena, Tok = CommonToken<'input>> = TreeNode<'input, 'arena, LabelKindsParserNodeKind, Tok>;

dbt_antlr_runtime::impl_deref! { parser => LabelKindsParser }
dbt_antlr_runtime::impl_node_kind! { LabelKindsParserNodeKind {
    ItemContext(ItemContextAll), ; FileContext(), ExprContext(), AtomContext(), TypeRefContext(), CallContext(), PropertyContext(), WildcardsContext(), 
    }; 
}

pub struct LabelKindsParserExt<'input, 'arena> {
	_pd: PhantomData<(&'input str, &'arena ())>,
}

impl<'input, 'arena> LabelKindsParserExt<'input, 'arena> {
}

dbt_antlr_runtime::impl_parser_recog! { LabelKindsParserExt, LabelKindsParserNodeKind, "LabelKinds.g4"; sempred (LabelKindsParserNode<'input, 'arena, TF::Tok>, LabelKindsParser) { 2 => expr_sempred, } }

impl<'input, 'arena, Input, TF> LabelKindsParser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
	fn expr_sempred(_ctx: Option<&'arena ExprContext<'input, 'arena, TF::Tok>>, pred_index:i32, recog: &mut <Self as Deref>::Target) -> bool
	 {
		match pred_index {
	        0 => {
			recog.precpred(None, 3)
		    }
	        1 => {
			recog.precpred(None, 2)
		    }
		    _ => true
		}
	}
}
//------------------- file ----------------
pub type FileContextAll<'input, 'arena, Tok = CommonToken<'input>> = FileContext<'input, 'arena, Tok>;

pub type FileContext<'input, 'arena, Tok = CommonToken<'input>> = BaseParserRuleContext<'input, 'arena, FileContextExt<'input, 'arena, Tok>, LabelKindsParserNodeKind, Tok>;
#[derive(Debug)]
pub struct FileContextExt<'input: 'arena, 'arena, Tok: Token + 'input = CommonToken<'input>> {
	pub item: Option<&'arena ItemContextAll<'input, 'arena, Tok>>,
	pub items: ArenaList<'arena, &'arena ItemContextAll<'input, 'arena, Tok>>,
	pub end: Option<&'arena Tok>,
    ph: PhantomData<(&'arena (), &'input Tok)>,
}

dbt_antlr_runtime::impl_ctx! { @plain LabelKindsParserNodeKind::FileContext, FileContextExt, RULE_file }

impl<'input: 'arena, 'arena, Tok: Token + 'input> FileContextExt<'input, 'arena, Tok>{
	fn create(arena: &'arena Arena, parent: Option<&'arena LabelKindsParserNode<'input, 'arena, Tok>>, invoking_state: i32) -> Result<&'arena mut LabelKindsParserNode<'input, 'arena, Tok>, ANTLRError>
    {
        BaseParserRuleContext::create(arena, parent, invoking_state, FileContextExt {
				end: None, 
				item: None, 
				items: ArenaList::new(), 
				ph: PhantomData
			}
		)
	}
}
pub trait FileContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    fn item_all(&self) -> Vec<&'arena ItemContextAll<'input, 'arena, Tok>>;
    fn item(&self, i: usize) -> Option<&'arena ItemContextAll<'input, 'arena, Tok>>;
    /// Retrieves first TerminalNode corresponding to token EOF
    /// Returns `None` if there is no child corresponding to token EOF
    fn EOF(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> FileContextAttrs<'input, 'arena, Tok> for FileContext<'input, 'arena, Tok>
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
        self.token_of_type(LabelKinds_EOF, 0)
    }
}

impl<'input, 'arena, Input, TF> LabelKindsParser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn file(&mut self,) -> Result<&'arena FileContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._file(-1)
	}

	fn _file(&mut self, _invoking_state: i32) -> Result<&'arena FileContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| FileContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena FileContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
        let mut _alt: i32;
		/*------- Outer Most Alt 1 -------*/
		{
		let tmp = recog._item(16)?;
		unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<FileContext<TF::Tok>>().unwrap().item = Some(tmp); } 
		let temp = unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<FileContext<TF::Tok>>().unwrap().item.clone().unwrap() };
		unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<FileContext<TF::Tok>>().unwrap().items.push(temp, recog.get_arena()); } 
		_alt = recog.base.adaptive_predict_sync(0, 21, &mut recog.err_handler)?;
		while { _alt!=2 && _alt!=INVALID_ALT } {
			if _alt==1 {
				{
				{
				recog.base.match_token(LabelKinds_T__0, 17, &mut recog.err_handler)?;
				let tmp = recog._item(18)?;
				unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<FileContext<TF::Tok>>().unwrap().item = Some(tmp); } 
				let temp = unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<FileContext<TF::Tok>>().unwrap().item.clone().unwrap() };
				unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<FileContext<TF::Tok>>().unwrap().items.push(temp, recog.get_arena()); } 
				}
				} 
			}
			_alt = recog.base.adaptive_predict_sync(0, 23, &mut recog.err_handler)?;
		}
		recog.base.match_token(LabelKinds_T__0, 24, &mut recog.err_handler)?;
		let tmp = recog.base.match_token(LabelKinds_EOF, 25, &mut recog.err_handler)?;
		unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<FileContext<TF::Tok>>().unwrap().end = Some(tmp); } 
		}
		})
	}
}
//------------------- item ----------------
#[derive(Debug)]
#[repr(C, u16)]
pub enum ItemContextAll<'input, 'arena, Tok = CommonToken<'input>>
where
    'input: 'arena,
    Tok: Token + 'input,
{
	AssignContext(AssignContext<'input, 'arena, Tok>),
	DeclareContext(DeclareContext<'input, 'arena, Tok>),
	SignedContext(SignedContext<'input, 'arena, Tok>),
	NegatedContext(NegatedContext<'input, 'arena, Tok>),
	InvokeContext(InvokeContext<'input, 'arena, Tok>),
	OptionalContext(OptionalContext<'input, 'arena, Tok>),
	MarkedContext(MarkedContext<'input, 'arena, Tok>),
	WildcardContext(WildcardContext<'input, 'arena, Tok>),
    Error(ItemContext<'input, 'arena, Tok>)
}

dbt_antlr_runtime::impl_rule_context! { ItemContextAll { } { AssignContext, DeclareContext, SignedContext, NegatedContext, InvokeContext, OptionalContext, MarkedContext, WildcardContext, Error, } }
dbt_antlr_runtime::impl_parser_rule_context! { ItemContextAll { } { AssignContext, DeclareContext, SignedContext, NegatedContext, InvokeContext, OptionalContext, MarkedContext, WildcardContext, Error, } }
dbt_antlr_runtime::impl_node_inner! { LabelKindsParserNodeKind::ItemContext::ItemContextAll { AssignContext, DeclareContext, SignedContext, NegatedContext, InvokeContext, OptionalContext, MarkedContext, WildcardContext, Error, } }

impl<'input, 'arena, Tok> Deref for ItemContextAll<'input, 'arena, Tok>
where
    'input: 'arena,
    Tok: Token + 'input,
{
	type Target = dyn ItemContextAttrs<'input, 'arena, Tok> + 'arena;
	fn deref(&self) -> &Self::Target{
		use ItemContextAll::*;
		match self{
			AssignContext(inner) => inner,
			DeclareContext(inner) => inner,
			SignedContext(inner) => inner,
			NegatedContext(inner) => inner,
			InvokeContext(inner) => inner,
			OptionalContext(inner) => inner,
			MarkedContext(inner) => inner,
			WildcardContext(inner) => inner,
            Error(inner) => inner
		}
	}
}

pub type ItemContext<'input, 'arena, Tok = CommonToken<'input>> = BaseParserRuleContext<'input, 'arena, ItemContextExt<'input, 'arena, Tok>, LabelKindsParserNodeKind, Tok>;
#[derive(Debug)]
pub struct ItemContextExt<'input: 'arena, 'arena, Tok: Token + 'input = CommonToken<'input>> {
    ph: PhantomData<(&'arena (), &'input Tok)>,
}

dbt_antlr_runtime::impl_ctx! { @labeled LabelKindsParserNodeKind::ItemContext, ItemContextAll, ItemContextExt, RULE_item }
impl<'input: 'arena, 'arena, Tok: Token + 'input> ItemContextExt<'input, 'arena, Tok>{
	fn create(arena: &'arena Arena, parent: Option<&'arena LabelKindsParserNode<'input, 'arena, Tok>>, invoking_state: i32) -> Result<&'arena mut LabelKindsParserNode<'input, 'arena, Tok>, ANTLRError>
    {
        BaseParserRuleContext::create(arena, parent, invoking_state, ItemContextExt {
				ph: PhantomData
			}
		)
	}
}
pub trait ItemContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
}

impl<'input, 'arena, Tok: Token + 'input> ItemContextAttrs<'input, 'arena, Tok> for ItemContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
}

pub type AssignContext<'input, 'arena, Tok = CommonToken<'input>> = BaseParserRuleContext<'input, 'arena, AssignContextExt<'input, 'arena, Tok>, LabelKindsParserNodeKind, Tok>;

pub trait AssignContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
	/// Retrieves first TerminalNode corresponding to token ID
	/// Returns `None` if there is no child corresponding to token ID
	fn ID(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
	fn expr(&self) -> Option<&'arena ExprContextAll<'input, 'arena, Tok>>;
}

impl<'input: 'arena, 'arena, Tok: Token + 'input> AssignContextAttrs<'input, 'arena, Tok> for AssignContext<'input, 'arena, Tok>
{
    /// Retrieves first TerminalNode corresponding to token ID
    /// Returns `None` if there is no child corresponding to token ID
    fn ID(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(LabelKinds_ID, 0)
    }
    fn expr(&self) -> Option<&'arena ExprContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
}
#[derive(Debug)]
pub struct AssignContextExt<'input: 'arena, 'arena, Tok: Token + 'input = CommonToken<'input>> {
	base: ItemContextExt<'input, 'arena, Tok>,
	pub key: Option<&'arena Tok>,
	pub value: Option<&'arena ExprContextAll<'input, 'arena, Tok>>,
    pd: PhantomData<(&'arena (), &'input Tok)>
}

dbt_antlr_runtime::impl_ctx! { @alt LabelKindsParserNodeKind::ItemContext, ItemContextAll::AssignContext, AssignContextExt, RULE_item }

impl<'input, 'arena, Tok> ItemContextAttrs<'input, 'arena, Tok> for AssignContext<'input, 'arena, Tok>
where
    'input: 'arena,
    Tok: Token + 'input,
{
}

impl<'input: 'arena, 'arena, Tok: Token + 'input> AssignContextExt<'input, 'arena, Tok> {
	fn new(base: ItemContextExt<'input, 'arena, Tok>) -> Self {
        Self {
            base,
            key:None, 
            value:None, 
            pd: PhantomData
        }
    }

	fn copy_from(src: &mut LabelKindsParserNode<'input, 'arena, Tok>) {
        let invoking_state = src.get_invoking_state();
        let ctx = {
            let Some(base_ctx): Option<&mut ItemContext<'input, 'arena, Tok>> = src.as_rule_context_mut() else {
                panic!("invalid node type for copy_from!");
            };
            let tmp = unsafe { std::ptr::read(base_ctx) };
            ItemContextAll::AssignContext(tmp.morph(|ext_src| Self::new(ext_src)))
        };
let _old = std::mem::replace(dbt_antlr_runtime::cast_unchecked!(src => mut ItemContextAll<'input, 'arena, Tok>), ctx);
        std::mem::forget(_old);
        src.set_invoking_state(invoking_state);
        src.node_tag = <Self as CustomRuleContext<'input, 'arena, Tok>>::node_tag();
	}
}

pub type DeclareContext<'input, 'arena, Tok = CommonToken<'input>> = BaseParserRuleContext<'input, 'arena, DeclareContextExt<'input, 'arena, Tok>, LabelKindsParserNodeKind, Tok>;

pub trait DeclareContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
	/// Retrieves all `TerminalNode`s corresponding to token ID in current rule
	fn ID_all(&self) -> Vec<&'arena TerminalNode<'input, 'arena, Tok>>;
	/// Retrieves 'i'th TerminalNode corresponding to token ID, starting from 0.
	/// Returns `None` if number of children corresponding to token ID is less than or equal to `i`.
	fn ID(&self, i: usize) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
	fn typeRef(&self) -> Option<&'arena TypeRefContextAll<'input, 'arena, Tok>>;
}

impl<'input: 'arena, 'arena, Tok: Token + 'input> DeclareContextAttrs<'input, 'arena, Tok> for DeclareContext<'input, 'arena, Tok>
{
    /// Retrieves all `TerminalNode`s corresponding to token ID in current rule
    fn ID_all(&self) -> Vec<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.tokens_of_type(LabelKinds_ID).collect()
    }
    /// Retrieves 'i'th TerminalNode corresponding to token ID, starting from 0.
    /// Returns `None` if number of children corresponding to token ID is less than or equal to `i`.
    fn ID(&self, i: usize) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(LabelKinds_ID, i)
    }
    fn typeRef(&self) -> Option<&'arena TypeRefContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
}
#[derive(Debug)]
pub struct DeclareContextExt<'input: 'arena, 'arena, Tok: Token + 'input = CommonToken<'input>> {
	base: ItemContextExt<'input, 'arena, Tok>,
	pub ID: Option<&'arena Tok>,
	pub names: ArenaList<'arena, &'arena Tok>,
	pub type_: Option<&'arena TypeRefContextAll<'input, 'arena, Tok>>,
    pd: PhantomData<(&'arena (), &'input Tok)>
}

dbt_antlr_runtime::impl_ctx! { @alt LabelKindsParserNodeKind::ItemContext, ItemContextAll::DeclareContext, DeclareContextExt, RULE_item }

impl<'input, 'arena, Tok> ItemContextAttrs<'input, 'arena, Tok> for DeclareContext<'input, 'arena, Tok>
where
    'input: 'arena,
    Tok: Token + 'input,
{
}

impl<'input: 'arena, 'arena, Tok: Token + 'input> DeclareContextExt<'input, 'arena, Tok> {
	fn new(base: ItemContextExt<'input, 'arena, Tok>) -> Self {
        Self {
            base,
            ID:None, 
            names: ArenaList::new(), 
            type_:None, 
            pd: PhantomData
        }
    }

	fn copy_from(src: &mut LabelKindsParserNode<'input, 'arena, Tok>) {
        let invoking_state = src.get_invoking_state();
        let ctx = {
            let Some(base_ctx): Option<&mut ItemContext<'input, 'arena, Tok>> = src.as_rule_context_mut() else {
                panic!("invalid node type for copy_from!");
            };
            let tmp = unsafe { std::ptr::read(base_ctx) };
            ItemContextAll::DeclareContext(tmp.morph(|ext_src| Self::new(ext_src)))
        };
let _old = std::mem::replace(dbt_antlr_runtime::cast_unchecked!(src => mut ItemContextAll<'input, 'arena, Tok>), ctx);
        std::mem::forget(_old);
        src.set_invoking_state(invoking_state);
        src.node_tag = <Self as CustomRuleContext<'input, 'arena, Tok>>::node_tag();
	}
}

pub type SignedContext<'input, 'arena, Tok = CommonToken<'input>> = BaseParserRuleContext<'input, 'arena, SignedContextExt<'input, 'arena, Tok>, LabelKindsParserNodeKind, Tok>;

pub trait SignedContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
	fn atom(&self) -> Option<&'arena AtomContextAll<'input, 'arena, Tok>>;
}

impl<'input: 'arena, 'arena, Tok: Token + 'input> SignedContextAttrs<'input, 'arena, Tok> for SignedContext<'input, 'arena, Tok>
{
    fn atom(&self) -> Option<&'arena AtomContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
}
#[derive(Debug)]
pub struct SignedContextExt<'input: 'arena, 'arena, Tok: Token + 'input = CommonToken<'input>> {
	base: ItemContextExt<'input, 'arena, Tok>,
	pub sign: Option<&'arena Tok>,
	pub s5: Option<&'arena Tok>,
	pub signs: ArenaList<'arena, &'arena Tok>,
	pub s6: Option<&'arena Tok>,
	pub _tset101: Option<&'arena Tok>,
	pub start: Option<&'arena AtomContextAll<'input, 'arena, Tok>>,
    pd: PhantomData<(&'arena (), &'input Tok)>
}

dbt_antlr_runtime::impl_ctx! { @alt LabelKindsParserNodeKind::ItemContext, ItemContextAll::SignedContext, SignedContextExt, RULE_item }

impl<'input, 'arena, Tok> ItemContextAttrs<'input, 'arena, Tok> for SignedContext<'input, 'arena, Tok>
where
    'input: 'arena,
    Tok: Token + 'input,
{
}

impl<'input: 'arena, 'arena, Tok: Token + 'input> SignedContextExt<'input, 'arena, Tok> {
	fn new(base: ItemContextExt<'input, 'arena, Tok>) -> Self {
        Self {
            base,
            sign:None, s5:None, s6:None, _tset101:None, 
            signs: ArenaList::new(), 
            start:None, 
            pd: PhantomData
        }
    }

	fn copy_from(src: &mut LabelKindsParserNode<'input, 'arena, Tok>) {
        let invoking_state = src.get_invoking_state();
        let ctx = {
            let Some(base_ctx): Option<&mut ItemContext<'input, 'arena, Tok>> = src.as_rule_context_mut() else {
                panic!("invalid node type for copy_from!");
            };
            let tmp = unsafe { std::ptr::read(base_ctx) };
            ItemContextAll::SignedContext(tmp.morph(|ext_src| Self::new(ext_src)))
        };
let _old = std::mem::replace(dbt_antlr_runtime::cast_unchecked!(src => mut ItemContextAll<'input, 'arena, Tok>), ctx);
        std::mem::forget(_old);
        src.set_invoking_state(invoking_state);
        src.node_tag = <Self as CustomRuleContext<'input, 'arena, Tok>>::node_tag();
	}
}

pub type NegatedContext<'input, 'arena, Tok = CommonToken<'input>> = BaseParserRuleContext<'input, 'arena, NegatedContextExt<'input, 'arena, Tok>, LabelKindsParserNodeKind, Tok>;

pub trait NegatedContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
}

impl<'input: 'arena, 'arena, Tok: Token + 'input> NegatedContextAttrs<'input, 'arena, Tok> for NegatedContext<'input, 'arena, Tok>
{
}
#[derive(Debug)]
pub struct NegatedContextExt<'input: 'arena, 'arena, Tok: Token + 'input = CommonToken<'input>> {
	base: ItemContextExt<'input, 'arena, Tok>,
	pub not: Option<&'arena Tok>,
	pub s1: Option<&'arena Tok>,
	pub rest: ArenaList<'arena, &'arena Tok>,
	pub _tset136: Option<&'arena Tok>,
    pd: PhantomData<(&'arena (), &'input Tok)>
}

dbt_antlr_runtime::impl_ctx! { @alt LabelKindsParserNodeKind::ItemContext, ItemContextAll::NegatedContext, NegatedContextExt, RULE_item }

impl<'input, 'arena, Tok> ItemContextAttrs<'input, 'arena, Tok> for NegatedContext<'input, 'arena, Tok>
where
    'input: 'arena,
    Tok: Token + 'input,
{
}

impl<'input: 'arena, 'arena, Tok: Token + 'input> NegatedContextExt<'input, 'arena, Tok> {
	fn new(base: ItemContextExt<'input, 'arena, Tok>) -> Self {
        Self {
            base,
            not:None, s1:None, _tset136:None, 
            rest: ArenaList::new(), 
            pd: PhantomData
        }
    }

	fn copy_from(src: &mut LabelKindsParserNode<'input, 'arena, Tok>) {
        let invoking_state = src.get_invoking_state();
        let ctx = {
            let Some(base_ctx): Option<&mut ItemContext<'input, 'arena, Tok>> = src.as_rule_context_mut() else {
                panic!("invalid node type for copy_from!");
            };
            let tmp = unsafe { std::ptr::read(base_ctx) };
            ItemContextAll::NegatedContext(tmp.morph(|ext_src| Self::new(ext_src)))
        };
let _old = std::mem::replace(dbt_antlr_runtime::cast_unchecked!(src => mut ItemContextAll<'input, 'arena, Tok>), ctx);
        std::mem::forget(_old);
        src.set_invoking_state(invoking_state);
        src.node_tag = <Self as CustomRuleContext<'input, 'arena, Tok>>::node_tag();
	}
}

pub type InvokeContext<'input, 'arena, Tok = CommonToken<'input>> = BaseParserRuleContext<'input, 'arena, InvokeContextExt<'input, 'arena, Tok>, LabelKindsParserNodeKind, Tok>;

pub trait InvokeContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
	fn call(&self) -> Option<&'arena CallContextAll<'input, 'arena, Tok>>;
}

impl<'input: 'arena, 'arena, Tok: Token + 'input> InvokeContextAttrs<'input, 'arena, Tok> for InvokeContext<'input, 'arena, Tok>
{
    fn call(&self) -> Option<&'arena CallContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
}
#[derive(Debug)]
pub struct InvokeContextExt<'input: 'arena, 'arena, Tok: Token + 'input = CommonToken<'input>> {
	base: ItemContextExt<'input, 'arena, Tok>,
	pub callee: Option<&'arena CallContextAll<'input, 'arena, Tok>>,
    pd: PhantomData<(&'arena (), &'input Tok)>
}

dbt_antlr_runtime::impl_ctx! { @alt LabelKindsParserNodeKind::ItemContext, ItemContextAll::InvokeContext, InvokeContextExt, RULE_item }

impl<'input, 'arena, Tok> ItemContextAttrs<'input, 'arena, Tok> for InvokeContext<'input, 'arena, Tok>
where
    'input: 'arena,
    Tok: Token + 'input,
{
}

impl<'input: 'arena, 'arena, Tok: Token + 'input> InvokeContextExt<'input, 'arena, Tok> {
	fn new(base: ItemContextExt<'input, 'arena, Tok>) -> Self {
        Self {
            base,
            callee:None, 
            pd: PhantomData
        }
    }

	fn copy_from(src: &mut LabelKindsParserNode<'input, 'arena, Tok>) {
        let invoking_state = src.get_invoking_state();
        let ctx = {
            let Some(base_ctx): Option<&mut ItemContext<'input, 'arena, Tok>> = src.as_rule_context_mut() else {
                panic!("invalid node type for copy_from!");
            };
            let tmp = unsafe { std::ptr::read(base_ctx) };
            ItemContextAll::InvokeContext(tmp.morph(|ext_src| Self::new(ext_src)))
        };
let _old = std::mem::replace(dbt_antlr_runtime::cast_unchecked!(src => mut ItemContextAll<'input, 'arena, Tok>), ctx);
        std::mem::forget(_old);
        src.set_invoking_state(invoking_state);
        src.node_tag = <Self as CustomRuleContext<'input, 'arena, Tok>>::node_tag();
	}
}

pub type OptionalContext<'input, 'arena, Tok = CommonToken<'input>> = BaseParserRuleContext<'input, 'arena, OptionalContextExt<'input, 'arena, Tok>, LabelKindsParserNodeKind, Tok>;

pub trait OptionalContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
	/// Retrieves first TerminalNode corresponding to token ID
	/// Returns `None` if there is no child corresponding to token ID
	fn ID(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
	/// Retrieves first TerminalNode corresponding to token INT
	/// Returns `None` if there is no child corresponding to token INT
	fn INT(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
}

impl<'input: 'arena, 'arena, Tok: Token + 'input> OptionalContextAttrs<'input, 'arena, Tok> for OptionalContext<'input, 'arena, Tok>
{
    /// Retrieves first TerminalNode corresponding to token ID
    /// Returns `None` if there is no child corresponding to token ID
    fn ID(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(LabelKinds_ID, 0)
    }
    /// Retrieves first TerminalNode corresponding to token INT
    /// Returns `None` if there is no child corresponding to token INT
    fn INT(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(LabelKinds_INT, 0)
    }
}
#[derive(Debug)]
pub struct OptionalContextExt<'input: 'arena, 'arena, Tok: Token + 'input = CommonToken<'input>> {
	base: ItemContextExt<'input, 'arena, Tok>,
	pub first: Option<&'arena Tok>,
	pub second: Option<&'arena Tok>,
    pd: PhantomData<(&'arena (), &'input Tok)>
}

dbt_antlr_runtime::impl_ctx! { @alt LabelKindsParserNodeKind::ItemContext, ItemContextAll::OptionalContext, OptionalContextExt, RULE_item }

impl<'input, 'arena, Tok> ItemContextAttrs<'input, 'arena, Tok> for OptionalContext<'input, 'arena, Tok>
where
    'input: 'arena,
    Tok: Token + 'input,
{
}

impl<'input: 'arena, 'arena, Tok: Token + 'input> OptionalContextExt<'input, 'arena, Tok> {
	fn new(base: ItemContextExt<'input, 'arena, Tok>) -> Self {
        Self {
            base,
            first:None, second:None, 
            pd: PhantomData
        }
    }

	fn copy_from(src: &mut LabelKindsParserNode<'input, 'arena, Tok>) {
        let invoking_state = src.get_invoking_state();
        let ctx = {
            let Some(base_ctx): Option<&mut ItemContext<'input, 'arena, Tok>> = src.as_rule_context_mut() else {
                panic!("invalid node type for copy_from!");
            };
            let tmp = unsafe { std::ptr::read(base_ctx) };
            ItemContextAll::OptionalContext(tmp.morph(|ext_src| Self::new(ext_src)))
        };
let _old = std::mem::replace(dbt_antlr_runtime::cast_unchecked!(src => mut ItemContextAll<'input, 'arena, Tok>), ctx);
        std::mem::forget(_old);
        src.set_invoking_state(invoking_state);
        src.node_tag = <Self as CustomRuleContext<'input, 'arena, Tok>>::node_tag();
	}
}

pub type MarkedContext<'input, 'arena, Tok = CommonToken<'input>> = BaseParserRuleContext<'input, 'arena, MarkedContextExt<'input, 'arena, Tok>, LabelKindsParserNodeKind, Tok>;

pub trait MarkedContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
}

impl<'input: 'arena, 'arena, Tok: Token + 'input> MarkedContextAttrs<'input, 'arena, Tok> for MarkedContext<'input, 'arena, Tok>
{
}
#[derive(Debug)]
pub struct MarkedContextExt<'input: 'arena, 'arena, Tok: Token + 'input = CommonToken<'input>> {
	base: ItemContextExt<'input, 'arena, Tok>,
	pub s10: Option<&'arena Tok>,
	pub marks: ArenaList<'arena, &'arena Tok>,
    pd: PhantomData<(&'arena (), &'input Tok)>
}

dbt_antlr_runtime::impl_ctx! { @alt LabelKindsParserNodeKind::ItemContext, ItemContextAll::MarkedContext, MarkedContextExt, RULE_item }

impl<'input, 'arena, Tok> ItemContextAttrs<'input, 'arena, Tok> for MarkedContext<'input, 'arena, Tok>
where
    'input: 'arena,
    Tok: Token + 'input,
{
}

impl<'input: 'arena, 'arena, Tok: Token + 'input> MarkedContextExt<'input, 'arena, Tok> {
	fn new(base: ItemContextExt<'input, 'arena, Tok>) -> Self {
        Self {
            base,
            s10:None, 
            marks: ArenaList::new(), 
            pd: PhantomData
        }
    }

	fn copy_from(src: &mut LabelKindsParserNode<'input, 'arena, Tok>) {
        let invoking_state = src.get_invoking_state();
        let ctx = {
            let Some(base_ctx): Option<&mut ItemContext<'input, 'arena, Tok>> = src.as_rule_context_mut() else {
                panic!("invalid node type for copy_from!");
            };
            let tmp = unsafe { std::ptr::read(base_ctx) };
            ItemContextAll::MarkedContext(tmp.morph(|ext_src| Self::new(ext_src)))
        };
let _old = std::mem::replace(dbt_antlr_runtime::cast_unchecked!(src => mut ItemContextAll<'input, 'arena, Tok>), ctx);
        std::mem::forget(_old);
        src.set_invoking_state(invoking_state);
        src.node_tag = <Self as CustomRuleContext<'input, 'arena, Tok>>::node_tag();
	}
}

pub type WildcardContext<'input, 'arena, Tok = CommonToken<'input>> = BaseParserRuleContext<'input, 'arena, WildcardContextExt<'input, 'arena, Tok>, LabelKindsParserNodeKind, Tok>;

pub trait WildcardContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
	fn wildcards(&self) -> Option<&'arena WildcardsContextAll<'input, 'arena, Tok>>;
}

impl<'input: 'arena, 'arena, Tok: Token + 'input> WildcardContextAttrs<'input, 'arena, Tok> for WildcardContext<'input, 'arena, Tok>
{
    fn wildcards(&self) -> Option<&'arena WildcardsContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
}
#[derive(Debug)]
pub struct WildcardContextExt<'input: 'arena, 'arena, Tok: Token + 'input = CommonToken<'input>> {
	base: ItemContextExt<'input, 'arena, Tok>,
	pub wild: Option<&'arena WildcardsContextAll<'input, 'arena, Tok>>,
    pd: PhantomData<(&'arena (), &'input Tok)>
}

dbt_antlr_runtime::impl_ctx! { @alt LabelKindsParserNodeKind::ItemContext, ItemContextAll::WildcardContext, WildcardContextExt, RULE_item }

impl<'input, 'arena, Tok> ItemContextAttrs<'input, 'arena, Tok> for WildcardContext<'input, 'arena, Tok>
where
    'input: 'arena,
    Tok: Token + 'input,
{
}

impl<'input: 'arena, 'arena, Tok: Token + 'input> WildcardContextExt<'input, 'arena, Tok> {
	fn new(base: ItemContextExt<'input, 'arena, Tok>) -> Self {
        Self {
            base,
            wild:None, 
            pd: PhantomData
        }
    }

	fn copy_from(src: &mut LabelKindsParserNode<'input, 'arena, Tok>) {
        let invoking_state = src.get_invoking_state();
        let ctx = {
            let Some(base_ctx): Option<&mut ItemContext<'input, 'arena, Tok>> = src.as_rule_context_mut() else {
                panic!("invalid node type for copy_from!");
            };
            let tmp = unsafe { std::ptr::read(base_ctx) };
            ItemContextAll::WildcardContext(tmp.morph(|ext_src| Self::new(ext_src)))
        };
let _old = std::mem::replace(dbt_antlr_runtime::cast_unchecked!(src => mut ItemContextAll<'input, 'arena, Tok>), ctx);
        std::mem::forget(_old);
        src.set_invoking_state(invoking_state);
        src.node_tag = <Self as CustomRuleContext<'input, 'arena, Tok>>::node_tag();
	}
}

impl<'input, 'arena, Input, TF> LabelKindsParser<'input, 'arena, Input, TF>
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
        dbt_antlr_runtime::check_thread_stack!(self._item(_invoking_state));
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| ItemContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena ItemContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		match recog.base.adaptive_predict_sync(7, 72, &mut recog.err_handler)? {
			1 =>{
				/*------- Outer Most Alt 1 -------*/
				recog.base.with_mut_ctx(|ctx| {
				    AssignContextExt::copy_from(ctx);
				});
				let _local_ctx_fn = |recog: &Self| -> &'arena AssignContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
				{
				let tmp = recog.base.match_token(LabelKinds_ID, 27, &mut recog.err_handler)?;
				unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<AssignContext<TF::Tok>>().unwrap().key = Some(tmp); } 
				recog.base.match_token(LabelKinds_T__1, 28, &mut recog.err_handler)?;
				let tmp = recog.expr_rec(0, 29)?;
				unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<AssignContext<TF::Tok>>().unwrap().value = Some(tmp); } 
				}
			}
		,
			2 =>{
				/*------- Outer Most Alt 2 -------*/
				recog.base.with_mut_ctx(|ctx| {
				    DeclareContextExt::copy_from(ctx);
				});
				let _local_ctx_fn = |recog: &Self| -> &'arena DeclareContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
				{
				let tmp = recog.base.match_token(LabelKinds_ID, 30, &mut recog.err_handler)?;
				unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<DeclareContext<TF::Tok>>().unwrap().ID = Some(tmp); } 
				let temp = unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<DeclareContext<TF::Tok>>().unwrap().ID.clone().unwrap() };
				unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<DeclareContext<TF::Tok>>().unwrap().names.push(temp, recog.get_arena()); } 
				_la = recog.base.input.la(1);
				while !(_la==LabelKinds_T__2) && !(_la==LabelKinds_T__3) && recog.err_handler.sync(&mut recog.base, 35)? {
					_la = recog.base.input.la(1);
				}
				while _la==LabelKinds_T__2 {
					{
					{
					recog.base.match_token(LabelKinds_T__2, 31, &mut recog.err_handler)?;
					let tmp = recog.base.match_token(LabelKinds_ID, 32, &mut recog.err_handler)?;
					unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<DeclareContext<TF::Tok>>().unwrap().ID = Some(tmp); } 
					let temp = unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<DeclareContext<TF::Tok>>().unwrap().ID.clone().unwrap() };
					unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<DeclareContext<TF::Tok>>().unwrap().names.push(temp, recog.get_arena()); } 
					}
					}
					_la = recog.base.input.la(1);
					while !(_la==LabelKinds_T__2) && !(_la==LabelKinds_T__3) && recog.err_handler.sync(&mut recog.base, 37)? {
						_la = recog.base.input.la(1);
					}
				}
				recog.base.match_token(LabelKinds_T__3, 38, &mut recog.err_handler)?;
				let tmp = recog._typeRef(39)?;
				unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<DeclareContext<TF::Tok>>().unwrap().type_ = Some(tmp); } 
				}
			}
		,
			3 =>{
				/*------- Outer Most Alt 3 -------*/
				recog.base.with_mut_ctx(|ctx| {
				    SignedContextExt::copy_from(ctx);
				});
				let _local_ctx_fn = |recog: &Self| -> &'arena SignedContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
				{
				unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<SignedContext<TF::Tok>>().unwrap().sign = recog.base.input.lt(1); }
				_la = recog.base.input.la(1);
				if { !(_la==LabelKinds_T__4 || _la==LabelKinds_T__5) } {
					let tmp = recog.err_handler.recover_inline(&mut recog.base, 40)?;
					unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<SignedContext<TF::Tok>>().unwrap().sign = Some(tmp); } 
				}
				else {
					if recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
					recog.err_handler.report_match(&mut recog.base);
					recog.base.consume(&mut recog.err_handler)?;
				}
				_la = recog.base.input.la(1);
				while !(_la==LabelKinds_T__4 || _la==LabelKinds_T__5) && !((((_la) & !0x3f) == 0 && ((1u64 << _la) & 204800) != 0)) && recog.err_handler.sync(&mut recog.base, 44)? {
					_la = recog.base.input.la(1);
				}
				while _la==LabelKinds_T__4 || _la==LabelKinds_T__5 {
					{
					{
					unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<SignedContext<TF::Tok>>().unwrap()._tset101 = recog.base.input.lt(1); }
					_la = recog.base.input.la(1);
					if { !(_la==LabelKinds_T__4 || _la==LabelKinds_T__5) } {
						let tmp = recog.err_handler.recover_inline(&mut recog.base, 41)?;
						unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<SignedContext<TF::Tok>>().unwrap()._tset101 = Some(tmp); } 
					}
					else {
						if recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
						recog.err_handler.report_match(&mut recog.base);
						recog.base.consume(&mut recog.err_handler)?;
					}
					let temp = unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<SignedContext<TF::Tok>>().unwrap()._tset101.clone().unwrap() };
					unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<SignedContext<TF::Tok>>().unwrap().signs.push(temp, recog.get_arena()); } 
					}
					}
					_la = recog.base.input.la(1);
					while !(_la==LabelKinds_T__4 || _la==LabelKinds_T__5) && !((((_la) & !0x3f) == 0 && ((1u64 << _la) & 204800) != 0)) && recog.err_handler.sync(&mut recog.base, 46)? {
						_la = recog.base.input.la(1);
					}
				}
				let tmp = recog._atom(47)?;
				unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<SignedContext<TF::Tok>>().unwrap().start = Some(tmp); } 
				}
			}
		,
			4 =>{
				/*------- Outer Most Alt 4 -------*/
				recog.base.with_mut_ctx(|ctx| {
				    NegatedContextExt::copy_from(ctx);
				});
				let _local_ctx_fn = |recog: &Self| -> &'arena NegatedContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
				{
				recog.base.match_token(LabelKinds_T__6, 48, &mut recog.err_handler)?;
				unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<NegatedContext<TF::Tok>>().unwrap().not = recog.base.input.lt(1); }
				_la = recog.base.input.la(1);
				if { _la <= 0 || (_la==LabelKinds_T__0 || _la==LabelKinds_T__6) } {
					let tmp = recog.err_handler.recover_inline(&mut recog.base, 49)?;
					unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<NegatedContext<TF::Tok>>().unwrap().not = Some(tmp); } 
				}
				else {
					if recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
					recog.err_handler.report_match(&mut recog.base);
					recog.base.consume(&mut recog.err_handler)?;
				}
				_la = recog.base.input.la(1);
				while (((_la) & !0x3f) == 0 && ((1u64 << _la) & 524284) != 0) {
					{
					{
					unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<NegatedContext<TF::Tok>>().unwrap()._tset136 = recog.base.input.lt(1); }
					_la = recog.base.input.la(1);
					if { _la <= 0 || (_la==LabelKinds_T__0) } {
						let tmp = recog.err_handler.recover_inline(&mut recog.base, 50)?;
						unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<NegatedContext<TF::Tok>>().unwrap()._tset136 = Some(tmp); } 
					}
					else {
						if recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
						recog.err_handler.report_match(&mut recog.base);
						recog.base.consume(&mut recog.err_handler)?;
					}
					let temp = unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<NegatedContext<TF::Tok>>().unwrap()._tset136.clone().unwrap() };
					unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<NegatedContext<TF::Tok>>().unwrap().rest.push(temp, recog.get_arena()); } 
					}
					}
					_la = recog.base.input.la(1);
				}
				}
			}
		,
			5 =>{
				/*------- Outer Most Alt 5 -------*/
				recog.base.with_mut_ctx(|ctx| {
				    InvokeContextExt::copy_from(ctx);
				});
				let _local_ctx_fn = |recog: &Self| -> &'arena InvokeContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
				{
				recog.base.match_token(LabelKinds_T__7, 56, &mut recog.err_handler)?;
				let tmp = recog._call(57, 2)?;
				unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<InvokeContext<TF::Tok>>().unwrap().callee = Some(tmp); } 
				}
			}
		,
			6 =>{
				/*------- Outer Most Alt 6 -------*/
				recog.base.with_mut_ctx(|ctx| {
				    OptionalContextExt::copy_from(ctx);
				});
				let _local_ctx_fn = |recog: &Self| -> &'arena OptionalContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
				{
				recog.base.match_token(LabelKinds_T__8, 58, &mut recog.err_handler)?;
				_la = recog.base.input.la(1);
				if _la==LabelKinds_ID {
					{
					let tmp = recog.base.match_token(LabelKinds_ID, 59, &mut recog.err_handler)?;
					unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<OptionalContext<TF::Tok>>().unwrap().first = Some(tmp); } 
					}
				}

				_la = recog.base.input.la(1);
				if _la==LabelKinds_INT {
					{
					let tmp = recog.base.match_token(LabelKinds_INT, 62, &mut recog.err_handler)?;
					unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<OptionalContext<TF::Tok>>().unwrap().second = Some(tmp); } 
					}
				}

				}
			}
		,
			7 =>{
				/*------- Outer Most Alt 7 -------*/
				recog.base.with_mut_ctx(|ctx| {
				    MarkedContextExt::copy_from(ctx);
				});
				let _local_ctx_fn = |recog: &Self| -> &'arena MarkedContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
				{
				_la = recog.base.input.la(1);
				while !(_la==LabelKinds_T__9) && recog.err_handler.sync(&mut recog.base, 66)? {
					_la = recog.base.input.la(1);
				}
				loop {
					{
					{
					let tmp = recog.base.match_token(LabelKinds_T__9, 65, &mut recog.err_handler)?;
					unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<MarkedContext<TF::Tok>>().unwrap().s10 = Some(tmp); } 
					let temp = unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<MarkedContext<TF::Tok>>().unwrap().s10.clone().unwrap() };
					unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<MarkedContext<TF::Tok>>().unwrap().marks.push(temp, recog.get_arena()); } 
					}
					}
					_la = recog.base.input.la(1);
					if !(_la==LabelKinds_T__9) {break}
				}
				}
			}
		,
			8 =>{
				/*------- Outer Most Alt 8 -------*/
				recog.base.with_mut_ctx(|ctx| {
				    WildcardContextExt::copy_from(ctx);
				});
				let _local_ctx_fn = |recog: &Self| -> &'arena WildcardContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
				{
				recog.base.match_token(LabelKinds_T__10, 70, &mut recog.err_handler)?;
				let tmp = recog._wildcards(71)?;
				unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<WildcardContext<TF::Tok>>().unwrap().wild = Some(tmp); } 
				}
			}

			_ => {}
		}
		})
	}
}
//------------------- expr ----------------
pub type ExprContextAll<'input, 'arena, Tok = CommonToken<'input>> = ExprContext<'input, 'arena, Tok>;

pub type ExprContext<'input, 'arena, Tok = CommonToken<'input>> = BaseParserRuleContext<'input, 'arena, ExprContextExt<'input, 'arena, Tok>, LabelKindsParserNodeKind, Tok>;
#[derive(Debug)]
pub struct ExprContextExt<'input: 'arena, 'arena, Tok: Token + 'input = CommonToken<'input>> {
	pub left: Option<&'arena ExprContextAll<'input, 'arena, Tok>>,
	pub operands: ArenaList<'arena, &'arena ExprContextAll<'input, 'arena, Tok>>,
	pub value: Option<&'arena AtomContextAll<'input, 'arena, Tok>>,
	pub op: Option<&'arena Tok>,
	pub right: Option<&'arena ExprContextAll<'input, 'arena, Tok>>,
	pub expr: Option<&'arena ExprContextAll<'input, 'arena, Tok>>,
    ph: PhantomData<(&'arena (), &'input Tok)>,
}

dbt_antlr_runtime::impl_ctx! { @plain LabelKindsParserNodeKind::ExprContext, ExprContextExt, RULE_expr }

impl<'input: 'arena, 'arena, Tok: Token + 'input> ExprContextExt<'input, 'arena, Tok>{
	fn create(arena: &'arena Arena, parent: Option<&'arena LabelKindsParserNode<'input, 'arena, Tok>>, invoking_state: i32) -> Result<&'arena mut LabelKindsParserNode<'input, 'arena, Tok>, ANTLRError>
    {
        BaseParserRuleContext::create(arena, parent, invoking_state, ExprContextExt {
				op: None, 
				left: None, value: None, right: None, expr: None, 
				operands: ArenaList::new(), 
				ph: PhantomData
			}
		)
	}
}
pub trait ExprContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    fn atom(&self) -> Option<&'arena AtomContextAll<'input, 'arena, Tok>>;
    fn expr_all(&self) -> Vec<&'arena ExprContextAll<'input, 'arena, Tok>>;
    fn expr(&self, i: usize) -> Option<&'arena ExprContextAll<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> ExprContextAttrs<'input, 'arena, Tok> for ExprContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    fn atom(&self) -> Option<&'arena AtomContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    fn expr_all(&self) -> Vec<&'arena ExprContextAll<'input, 'arena, Tok>> {
        self.children_of_type().collect()
    }
    fn expr(&self, i: usize) -> Option<&'arena ExprContextAll<'input, 'arena, Tok>> {
        self.child_of_type(i)
    }
}

impl<'input, 'arena, Input, TF> LabelKindsParser<'input, 'arena, Input, TF>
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
		let _startState = 4;
        let mut _alt: i32;
		/*------- Outer Most Alt 1 -------*/
		{
		{
		let tmp = recog._atom(75)?;
		unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<ExprContext<TF::Tok>>().unwrap().value = Some(tmp); } 
		}
		let tmp = recog.input.lt(-1);
		recog.base.with_mut_ctx(|ctx| { ctx.set_stop(tmp.map(|t| t as _)); });
		_alt = recog.get_interpreter().adaptive_predict(9, 85, &mut recog.base)?;
		while { _alt!=2 && _alt!=INVALID_ALT } {
			if _alt==1 {
				recog.trigger_exit_rule_event()?;
				{
				match recog.base.adaptive_predict_sync(8, 83, &mut recog.err_handler)? {
					1 =>{
						{
						/*recRuleAltStartAction*/
						let tmp = ExprContextExt::create(recog.get_arena(), _parentctx, _parentState)?;
						let _prevctx = recog.push_new_recursion_context(tmp.into(), _startState)?;
						recog.base.with_mut_ctx(|ctx| {
						ctx.as_rule_context_mut::<ExprContext<TF::Tok>>().unwrap().left = Some(_prevctx.as_rule_context().unwrap());
						});

						if !({recog.precpred(None, 3)}) {
							Err(ANTLRError::failed_predicate(&mut recog.base, 77, Some("recog.precpred(None, 3)".to_owned()), None))?;
						}
						let tmp = recog.base.match_token(LabelKinds_T__11, 78, &mut recog.err_handler)?;
						unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<ExprContext<TF::Tok>>().unwrap().op = Some(tmp); } 
						let tmp = recog.expr_rec(4, 79)?;
						unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<ExprContext<TF::Tok>>().unwrap().right = Some(tmp); } 
						}
					}
				,
					2 =>{
						{
						/*recRuleAltStartAction*/
						let tmp = ExprContextExt::create(recog.get_arena(), _parentctx, _parentState)?;
						let _prevctx = recog.push_new_recursion_context(tmp.into(), _startState)?;
						let arena = recog.get_arena();
						recog.base.with_mut_ctx(|ctx| {
						ctx.as_rule_context_mut::<ExprContext<TF::Tok>>().unwrap().operands.push(_prevctx.as_rule_context().unwrap(), arena);
						});

						if !({recog.precpred(None, 2)}) {
							Err(ANTLRError::failed_predicate(&mut recog.base, 80, Some("recog.precpred(None, 2)".to_owned()), None))?;
						}
						recog.base.match_token(LabelKinds_T__4, 81, &mut recog.err_handler)?;
						let tmp = recog.expr_rec(3, 82)?;
						unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<ExprContext<TF::Tok>>().unwrap().expr = Some(tmp); } 
						let temp = unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<ExprContext<TF::Tok>>().unwrap().expr.clone().unwrap() };
						unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<ExprContext<TF::Tok>>().unwrap().operands.push(temp, recog.get_arena()); } 
						}
					}

					_ => {}
				}
				} 
			}
			_alt = recog.get_interpreter().adaptive_predict(9, 87, &mut recog.base)?;
		}
		}
		})
	}
}
//------------------- atom ----------------
pub type AtomContextAll<'input, 'arena, Tok = CommonToken<'input>> = AtomContext<'input, 'arena, Tok>;

pub type AtomContext<'input, 'arena, Tok = CommonToken<'input>> = BaseParserRuleContext<'input, 'arena, AtomContextExt<'input, 'arena, Tok>, LabelKindsParserNodeKind, Tok>;
#[derive(Debug)]
pub struct AtomContextExt<'input: 'arena, 'arena, Tok: Token + 'input = CommonToken<'input>> {
	pub inner: Option<&'arena ExprContextAll<'input, 'arena, Tok>>,
    ph: PhantomData<(&'arena (), &'input Tok)>,
}

dbt_antlr_runtime::impl_ctx! { @plain LabelKindsParserNodeKind::AtomContext, AtomContextExt, RULE_atom }

impl<'input: 'arena, 'arena, Tok: Token + 'input> AtomContextExt<'input, 'arena, Tok>{
	fn create(arena: &'arena Arena, parent: Option<&'arena LabelKindsParserNode<'input, 'arena, Tok>>, invoking_state: i32) -> Result<&'arena mut LabelKindsParserNode<'input, 'arena, Tok>, ANTLRError>
    {
        BaseParserRuleContext::create(arena, parent, invoking_state, AtomContextExt {
				inner: None, 
				ph: PhantomData
			}
		)
	}
}
pub trait AtomContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    /// Retrieves first TerminalNode corresponding to token INT
    /// Returns `None` if there is no child corresponding to token INT
    fn INT(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    /// Retrieves first TerminalNode corresponding to token ID
    /// Returns `None` if there is no child corresponding to token ID
    fn ID(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    fn expr(&self) -> Option<&'arena ExprContextAll<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> AtomContextAttrs<'input, 'arena, Tok> for AtomContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    /// Retrieves first TerminalNode corresponding to token INT
    /// Returns `None` if there is no child corresponding to token INT
    fn INT(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(LabelKinds_INT, 0)
    }
    /// Retrieves first TerminalNode corresponding to token ID
    /// Returns `None` if there is no child corresponding to token ID
    fn ID(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(LabelKinds_ID, 0)
    }
    fn expr(&self) -> Option<&'arena ExprContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
}

impl<'input, 'arena, Input, TF> LabelKindsParser<'input, 'arena, Input, TF>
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
		loop {
		match recog.base.input.la(1) {
		    LabelKinds_INT  => {
		        /*------- Outer Most Alt 1 -------*/
		        {
		        recog.base.match_token(LabelKinds_INT, 88, &mut recog.err_handler)?;
		        }}
		    LabelKinds_ID  => {
		        /*------- Outer Most Alt 2 -------*/
		        {
		        recog.base.match_token(LabelKinds_ID, 89, &mut recog.err_handler)?;
		        }}
		    LabelKinds_T__12  => {
		        /*------- Outer Most Alt 3 -------*/
		        {
		        recog.base.match_token(LabelKinds_T__12, 90, &mut recog.err_handler)?;
		        let tmp = recog.expr_rec(0, 91)?;
		        unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<AtomContext<TF::Tok>>().unwrap().inner = Some(tmp); } 
		        recog.base.match_token(LabelKinds_T__13, 92, &mut recog.err_handler)?;
		        }}
			_ => {
				recog.base.sync_or_no_alt(94, &mut recog.err_handler)?;
				continue
			}
		}
		break
		}
		})
	}
}
//------------------- typeRef ----------------
pub type TypeRefContextAll<'input, 'arena, Tok = CommonToken<'input>> = TypeRefContext<'input, 'arena, Tok>;

pub type TypeRefContext<'input, 'arena, Tok = CommonToken<'input>> = BaseParserRuleContext<'input, 'arena, TypeRefContextExt<'input, 'arena, Tok>, LabelKindsParserNodeKind, Tok>;
#[derive(Debug)]
pub struct TypeRefContextExt<'input: 'arena, 'arena, Tok: Token + 'input = CommonToken<'input>> {
	pub ID: Option<&'arena Tok>,
    ph: PhantomData<(&'arena (), &'input Tok)>,
}

dbt_antlr_runtime::impl_ctx! { @plain LabelKindsParserNodeKind::TypeRefContext, TypeRefContextExt, RULE_typeRef }

impl<'input: 'arena, 'arena, Tok: Token + 'input> TypeRefContextExt<'input, 'arena, Tok>{
	fn create(arena: &'arena Arena, parent: Option<&'arena LabelKindsParserNode<'input, 'arena, Tok>>, invoking_state: i32) -> Result<&'arena mut LabelKindsParserNode<'input, 'arena, Tok>, ANTLRError>
    {
        BaseParserRuleContext::create(arena, parent, invoking_state, TypeRefContextExt {
				ID: None, 
				ph: PhantomData
			}
		)
	}
}
pub trait TypeRefContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    /// Retrieves first TerminalNode corresponding to token ID
    /// Returns `None` if there is no child corresponding to token ID
    fn ID(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> TypeRefContextAttrs<'input, 'arena, Tok> for TypeRefContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    /// Retrieves first TerminalNode corresponding to token ID
    /// Returns `None` if there is no child corresponding to token ID
    fn ID(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(LabelKinds_ID, 0)
    }
}

impl<'input, 'arena, Input, TF> LabelKindsParser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn typeRef(&mut self,) -> Result<&'arena TypeRefContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._typeRef(-1)
	}

	fn _typeRef(&mut self, _invoking_state: i32) -> Result<&'arena TypeRefContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::check_thread_stack!(self._typeRef(_invoking_state));
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| TypeRefContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena TypeRefContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		/*------- Outer Most Alt 1 -------*/
		{
		let tmp = recog.base.match_token(LabelKinds_ID, 96, &mut recog.err_handler)?;
		unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<TypeRefContext<TF::Tok>>().unwrap().ID = Some(tmp); } 
		 let _ = recog.ctx().unwrap().as_rule_context::<TypeRefContext<TF::Tok>>().unwrap().ID.as_ref(); 
		}
		})
	}
}
//------------------- call ----------------
pub type CallContextAll<'input, 'arena, Tok = CommonToken<'input>> = CallContext<'input, 'arena, Tok>;

pub type CallContext<'input, 'arena, Tok = CommonToken<'input>> = BaseParserRuleContext<'input, 'arena, CallContextExt<'input, 'arena, Tok>, LabelKindsParserNodeKind, Tok>;
#[derive(Debug)]
pub struct CallContextExt<'input: 'arena, 'arena, Tok: Token + 'input = CommonToken<'input>> {
	pub depth: i32,
	pub name: Option<&'arena Tok>,
    ph: PhantomData<(&'arena (), &'input Tok)>,
}

dbt_antlr_runtime::impl_ctx! { @plain LabelKindsParserNodeKind::CallContext, CallContextExt, RULE_call }

impl<'input: 'arena, 'arena, Tok: Token + 'input> CallContextExt<'input, 'arena, Tok>{
	fn create(arena: &'arena Arena, parent: Option<&'arena LabelKindsParserNode<'input, 'arena, Tok>>, invoking_state: i32, depth: i32) -> Result<&'arena mut LabelKindsParserNode<'input, 'arena, Tok>, ANTLRError>
    {
		let mut _init_depth = 0;

		 _init_depth = depth;

        BaseParserRuleContext::create(arena, parent, invoking_state, CallContextExt {
				name: None, 
				depth: _init_depth, 
				ph: PhantomData
			}
		)
	}
}
pub trait CallContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    fn get_depth(&self) -> &i32; 
    fn set_depth(&mut self,attr: i32); 
    /// Retrieves first TerminalNode corresponding to token ID
    /// Returns `None` if there is no child corresponding to token ID
    fn ID(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    fn property(&self) -> Option<&'arena PropertyContextAll<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> CallContextAttrs<'input, 'arena, Tok> for CallContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    fn get_depth(&self) -> &i32 { &self.deref().depth }  
    fn set_depth(&mut self,attr: i32) { self.deref_mut().depth = attr; }  
    /// Retrieves first TerminalNode corresponding to token ID
    /// Returns `None` if there is no child corresponding to token ID
    fn ID(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(LabelKinds_ID, 0)
    }
    fn property(&self) -> Option<&'arena PropertyContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
}

impl<'input, 'arena, Input, TF> LabelKindsParser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn call(&mut self,depth: i32) -> Result<&'arena CallContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._call(-1, depth)
	}

	fn _call(&mut self, _invoking_state: i32, depth: i32) -> Result<&'arena CallContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| CallContextExt::create(recog.get_arena(), _parentctx, _invoking_state, depth); {
        let _local_ctx_fn = |recog: &Self| -> &'arena CallContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		/*------- Outer Most Alt 1 -------*/
		{
		let tmp = recog.base.match_token(LabelKinds_ID, 99, &mut recog.err_handler)?;
		unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<CallContext<TF::Tok>>().unwrap().name = Some(tmp); } 
		_la = recog.base.input.la(1);
		if _la==LabelKinds_T__14 {
			{
			recog._property(100)?;
			}
		}

		}
		})
	}
}
//------------------- property ----------------
pub type PropertyContextAll<'input, 'arena, Tok = CommonToken<'input>> = PropertyContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { LabelKindsParserNodeKind, PropertyContext, PropertyContextExt, RULE_property }

pub trait PropertyContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
}

impl<'input, 'arena, Tok: Token + 'input> PropertyContextAttrs<'input, 'arena, Tok> for PropertyContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
}

impl<'input, 'arena, Input, TF> LabelKindsParser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn property(&mut self,) -> Result<&'arena PropertyContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._property(-1)
	}

	fn _property(&mut self, _invoking_state: i32) -> Result<&'arena PropertyContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| PropertyContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena PropertyContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		/*------- Outer Most Alt 1 -------*/
		{
		recog.base.match_token(LabelKinds_T__14, 103, &mut recog.err_handler)?;
		}
		})
	}
}
//------------------- wildcards ----------------
pub type WildcardsContextAll<'input, 'arena, Tok = CommonToken<'input>> = WildcardsContext<'input, 'arena, Tok>;

pub type WildcardsContext<'input, 'arena, Tok = CommonToken<'input>> = BaseParserRuleContext<'input, 'arena, WildcardsContextExt<'input, 'arena, Tok>, LabelKindsParserNodeKind, Tok>;
#[derive(Debug)]
pub struct WildcardsContextExt<'input: 'arena, 'arena, Tok: Token + 'input = CommonToken<'input>> {
	pub head: Option<&'arena Tok>,
	pub _wild106: Option<&'arena Tok>,
	pub tail: ArenaList<'arena, &'arena Tok>,
	pub _wild107: Option<&'arena Tok>,
    ph: PhantomData<(&'arena (), &'input Tok)>,
}

dbt_antlr_runtime::impl_ctx! { @plain LabelKindsParserNodeKind::WildcardsContext, WildcardsContextExt, RULE_wildcards }

impl<'input: 'arena, 'arena, Tok: Token + 'input> WildcardsContextExt<'input, 'arena, Tok>{
	fn create(arena: &'arena Arena, parent: Option<&'arena LabelKindsParserNode<'input, 'arena, Tok>>, invoking_state: i32) -> Result<&'arena mut LabelKindsParserNode<'input, 'arena, Tok>, ANTLRError>
    {
        BaseParserRuleContext::create(arena, parent, invoking_state, WildcardsContextExt {
				head: None, _wild106: None, _wild107: None, 
				tail: ArenaList::new(), 
				ph: PhantomData
			}
		)
	}
}
pub trait WildcardsContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
}

impl<'input, 'arena, Tok: Token + 'input> WildcardsContextAttrs<'input, 'arena, Tok> for WildcardsContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
}

impl<'input, 'arena, Input, TF> LabelKindsParser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn wildcards(&mut self,) -> Result<&'arena WildcardsContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._wildcards(-1)
	}

	fn _wildcards(&mut self, _invoking_state: i32) -> Result<&'arena WildcardsContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| WildcardsContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena WildcardsContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		/*------- Outer Most Alt 1 -------*/
		{
		let tmp = recog.base.match_wildcard(105, &mut recog.err_handler)?;
		unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<WildcardsContext<TF::Tok>>().unwrap().head = Some(tmp); } 
		let tmp = recog.base.match_wildcard(106, &mut recog.err_handler)?;
		unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<WildcardsContext<TF::Tok>>().unwrap()._wild106 = Some(tmp); } 
		let temp = unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<WildcardsContext<TF::Tok>>().unwrap()._wild106.clone().unwrap() };
		unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<WildcardsContext<TF::Tok>>().unwrap().tail.push(temp, recog.get_arena()); } 
		let tmp = recog.base.match_wildcard(107, &mut recog.err_handler)?;
		unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<WildcardsContext<TF::Tok>>().unwrap()._wild107 = Some(tmp); } 
		let temp = unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<WildcardsContext<TF::Tok>>().unwrap()._wild107.clone().unwrap() };
		unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<WildcardsContext<TF::Tok>>().unwrap().tail.push(temp, recog.get_arena()); } 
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
    ATN\x01\x01$n\x08\x03\x0c\x01\n\x01\x02\x02\0\x06\0\x01\x02\0\0\x04\
    \x04\x04\x04\x04\x04\x04\x02\x01\x20\x07\"\x02\x01\x8c\x01\x072\x02\
    \x01\x8c\x01\x07\"\x02\x01\xb0\x01\x07\"\x02\x01\xb0\x01\x07\"\x02\
    \x01\xb2\x01\x07\"\x02\x01\xb6\x01\x07\"\x02\x01\xb6\x01\x07!\r\x03\
    \x01\n\x01\x15\x02\x01\x03\x01\x04\x05\x02\x01\x03\x08\x01\x06J\x02\
    \x01\x03\x11\x0c\x02\x01\x04\t\x01\x03\x01\x15\x02\x01\x15\x01\x01\
    \x011!\x02\x15\x20\x01\x15\x04\x01\x03\x02X\x01\x05\n\x20\x01\x15\
    \x06\x01\x05\x04\x20\x05\x02\x01\x03\x08\x01\x06J\x02\x01\x03\x11\
    \x0c\x02\x01\x04\t\x01\x03\x01\x15\x08\x01\x03\x04D\x01\x07\x08\0\
    \x01\x07\x04\0\x05\x02\x01\x01\x08\x01\x06J\x02\x01\x03\x11\x0c\x02\
    \x01\x04\t\x01\x03\x01\x03\x034\x01\x15\x0e\x01\x08\x08\x01\x01\x08\
    \x04\x02\x05\x02\x01\x01\x08\x01\x06J\x02\x01\x03\x11\x0c\x02\x01&\t\
    \x01\x03\x01\x15\x10\x01\x03\x05\x20\x01\x05\x04\x12\x01\x05\x04\x20\
    C\x02\x02\x01\x01\x11\x08\x01\x04\x01\x05\x04\"C\x02\x02\x01\x01\x11\
    \x08\x01\x12\x01\x05\x04\x14\x04\x02\x01\x01\x08\x11K\x02\x01\x03\
    \x11\x0c\x01\x01\x08\x01\x15\x16\x01\x03\x07\x04C\x02\x08\x01Y\x01S\
    \x01?\x01/\x01\x1f\x01\x1b\x01\x0b\x01\x03\x08\x01\x8b\x01!\x02\x16\
    \x04\x01\x01\x13\x03\x01\x01\x12\x01\x1a\x06\x01\x15\x18\x01#\x02\n\
    \x08\x01\x1a\x04\x01\x15\n\x01#\x02\x04\x06E\x02\x02\x01\x0b\x01\x05\
    \x08\x01\x06\xca\x02\x01\x03\x11\x0c\x02\x01\xa1\x01\t\x01\x03!\x02\
    \x05\x0e\"\x01\x05\x0c\x20\x01\x15\x1a\x01\x13\x02\x01\x15\x1c\x01\
    \x01\x04C\x02\x03\x01\x0b\x01\t\x01\x07\x08\x01\xaf\x01!\x02\x15\x20\
    \x01\x16\x08\x01\x01\x01\xb1\x01!\x02\x05\x04\x20\x01\x03\x06\x04C\
    \x02\x02\x01\x01\x11\x08\x01\xb5\x01!\x02\x15\x1e\x01\x01\xb5\x01!\
    \x02\x19\x01\x19\x01\x19\x01\x01\xb9\x01A\0*\x1c\x12\x12\x0e\x06\n\
    \x08\x16\x04\x12\x0e";