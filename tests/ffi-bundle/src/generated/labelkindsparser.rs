// Generated from LabelKinds.g4 by dbt-antlr 0.16
use dbt_antlr_runtime::prelude::*;
use dbt_antlr_runtime::atn::ParserATNSimulatorManager as ATNSimulatorManager;
dbt_antlr_runtime::check_version!("0","16");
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
	pub fn file(&mut self,) -> Result<&'arena FileContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, FileContext<TF::Tok>, RULE_file, 0, |_parentctx| FileContextExt::create(recog.get_arena(), _parentctx, recog.get_state()); {
        let _local_ctx_fn = |recog: &Self| -> &'arena FileContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
        let mut _alt: i32;
		/*------- Outer Most Alt 1 -------*/
		{
		recog.base.set_state(16);
		let tmp = recog.item()?;
		unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<FileContext<TF::Tok>>().unwrap().item = Some(tmp); } 
		let temp = unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<FileContext<TF::Tok>>().unwrap().item.clone().unwrap() };
		unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<FileContext<TF::Tok>>().unwrap().items.push(temp, recog.get_arena()); } 
		recog.base.set_state(21);
		recog.err_handler.sync(&mut recog.base)?;
		_alt = recog.get_interpreter().adaptive_predict(0,&mut recog.base)?;
		while { _alt!=2 && _alt!=INVALID_ALT } {
			if _alt==1 {
				{
				{
				recog.base.set_state(17);
				recog.base.match_token(LabelKinds_T__0,&mut recog.err_handler)?;
				recog.base.set_state(18);
				let tmp = recog.item()?;
				unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<FileContext<TF::Tok>>().unwrap().item = Some(tmp); } 
				let temp = unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<FileContext<TF::Tok>>().unwrap().item.clone().unwrap() };
				unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<FileContext<TF::Tok>>().unwrap().items.push(temp, recog.get_arena()); } 
				}
				} 
			}
			recog.base.set_state(23);
			recog.err_handler.sync(&mut recog.base)?;
			_alt = recog.get_interpreter().adaptive_predict(0,&mut recog.base)?;
		}
		recog.base.set_state(24);
		recog.base.match_token(LabelKinds_T__0,&mut recog.err_handler)?;
		recog.base.set_state(25);
		let tmp = recog.base.match_token(LabelKinds_EOF,&mut recog.err_handler)?;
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
	pub fn item(&mut self,) -> Result<&'arena ItemContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::check_thread_stack!(self.item());
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, ItemContext<TF::Tok>, RULE_item, 2, |_parentctx| ItemContextExt::create(recog.get_arena(), _parentctx, recog.get_state()); {
        let _local_ctx_fn = |recog: &Self| -> &'arena ItemContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		recog.base.set_state(72);
		recog.err_handler.sync(&mut recog.base)?;
		match recog.get_interpreter().adaptive_predict(7,&mut recog.base)? {
			1 =>{
				/*------- Outer Most Alt 1 -------*/
				recog.base.with_mut_ctx(|ctx| {
				    AssignContextExt::copy_from(ctx);
				});
				let _local_ctx_fn = |recog: &Self| -> &'arena AssignContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
				{
				recog.base.set_state(27);
				let tmp = recog.base.match_token(LabelKinds_ID,&mut recog.err_handler)?;
				unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<AssignContext<TF::Tok>>().unwrap().key = Some(tmp); } 
				recog.base.set_state(28);
				recog.base.match_token(LabelKinds_T__1,&mut recog.err_handler)?;
				recog.base.set_state(29);
				let tmp = recog.expr_rec(0)?;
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
				recog.base.set_state(30);
				let tmp = recog.base.match_token(LabelKinds_ID,&mut recog.err_handler)?;
				unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<DeclareContext<TF::Tok>>().unwrap().ID = Some(tmp); } 
				let temp = unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<DeclareContext<TF::Tok>>().unwrap().ID.clone().unwrap() };
				unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<DeclareContext<TF::Tok>>().unwrap().names.push(temp, recog.get_arena()); } 
				recog.base.set_state(35);
				recog.err_handler.sync(&mut recog.base)?;
				_la = recog.base.input.la(1);
				while _la==LabelKinds_T__2 {
					{
					{
					recog.base.set_state(31);
					recog.base.match_token(LabelKinds_T__2,&mut recog.err_handler)?;
					recog.base.set_state(32);
					let tmp = recog.base.match_token(LabelKinds_ID,&mut recog.err_handler)?;
					unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<DeclareContext<TF::Tok>>().unwrap().ID = Some(tmp); } 
					let temp = unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<DeclareContext<TF::Tok>>().unwrap().ID.clone().unwrap() };
					unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<DeclareContext<TF::Tok>>().unwrap().names.push(temp, recog.get_arena()); } 
					}
					}
					recog.base.set_state(37);
					recog.err_handler.sync(&mut recog.base)?;
					_la = recog.base.input.la(1);
				}
				recog.base.set_state(38);
				recog.base.match_token(LabelKinds_T__3,&mut recog.err_handler)?;
				recog.base.set_state(39);
				let tmp = recog.typeRef()?;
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
				recog.base.set_state(40);
				unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<SignedContext<TF::Tok>>().unwrap().sign = recog.base.input.lt(1); }
				_la = recog.base.input.la(1);
				if { !(_la==LabelKinds_T__4 || _la==LabelKinds_T__5) } {
					let tmp = recog.err_handler.recover_inline(&mut recog.base)?;
					unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<SignedContext<TF::Tok>>().unwrap().sign = Some(tmp); } 
				}
				else {
					if recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
					recog.err_handler.report_match(&mut recog.base);
					recog.base.consume(&mut recog.err_handler)?;
				}
				recog.base.set_state(44);
				recog.err_handler.sync(&mut recog.base)?;
				_la = recog.base.input.la(1);
				while _la==LabelKinds_T__4 || _la==LabelKinds_T__5 {
					{
					{
					recog.base.set_state(41);
					unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<SignedContext<TF::Tok>>().unwrap()._tset101 = recog.base.input.lt(1); }
					_la = recog.base.input.la(1);
					if { !(_la==LabelKinds_T__4 || _la==LabelKinds_T__5) } {
						let tmp = recog.err_handler.recover_inline(&mut recog.base)?;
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
					recog.base.set_state(46);
					recog.err_handler.sync(&mut recog.base)?;
					_la = recog.base.input.la(1);
				}
				recog.base.set_state(47);
				let tmp = recog.atom()?;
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
				recog.base.set_state(48);
				recog.base.match_token(LabelKinds_T__6,&mut recog.err_handler)?;
				recog.base.set_state(49);
				unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<NegatedContext<TF::Tok>>().unwrap().not = recog.base.input.lt(1); }
				_la = recog.base.input.la(1);
				if { _la <= 0 || (_la==LabelKinds_T__0 || _la==LabelKinds_T__6) } {
					let tmp = recog.err_handler.recover_inline(&mut recog.base)?;
					unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<NegatedContext<TF::Tok>>().unwrap().not = Some(tmp); } 
				}
				else {
					if recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
					recog.err_handler.report_match(&mut recog.base);
					recog.base.consume(&mut recog.err_handler)?;
				}
				recog.base.set_state(53);
				recog.err_handler.sync(&mut recog.base)?;
				_la = recog.base.input.la(1);
				while (((_la) & !0x3f) == 0 && ((1u64 << _la) & 524284) != 0) {
					{
					{
					recog.base.set_state(50);
					unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<NegatedContext<TF::Tok>>().unwrap()._tset136 = recog.base.input.lt(1); }
					_la = recog.base.input.la(1);
					if { _la <= 0 || (_la==LabelKinds_T__0) } {
						let tmp = recog.err_handler.recover_inline(&mut recog.base)?;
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
					recog.base.set_state(55);
					recog.err_handler.sync(&mut recog.base)?;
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
				recog.base.set_state(56);
				recog.base.match_token(LabelKinds_T__7,&mut recog.err_handler)?;
				recog.base.set_state(57);
				let tmp = recog.call(2)?;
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
				recog.base.set_state(58);
				recog.base.match_token(LabelKinds_T__8,&mut recog.err_handler)?;
				recog.base.set_state(60);
				recog.err_handler.sync(&mut recog.base)?;
				_la = recog.base.input.la(1);
				if _la==LabelKinds_ID {
					{
					recog.base.set_state(59);
					let tmp = recog.base.match_token(LabelKinds_ID,&mut recog.err_handler)?;
					unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<OptionalContext<TF::Tok>>().unwrap().first = Some(tmp); } 
					}
				}

				recog.base.set_state(63);
				recog.err_handler.sync(&mut recog.base)?;
				_la = recog.base.input.la(1);
				if _la==LabelKinds_INT {
					{
					recog.base.set_state(62);
					let tmp = recog.base.match_token(LabelKinds_INT,&mut recog.err_handler)?;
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
				recog.base.set_state(66); 
				recog.err_handler.sync(&mut recog.base)?;
				_la = recog.base.input.la(1);
				loop {
					{
					{
					recog.base.set_state(65);
					let tmp = recog.base.match_token(LabelKinds_T__9,&mut recog.err_handler)?;
					unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<MarkedContext<TF::Tok>>().unwrap().s10 = Some(tmp); } 
					let temp = unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<MarkedContext<TF::Tok>>().unwrap().s10.clone().unwrap() };
					unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<MarkedContext<TF::Tok>>().unwrap().marks.push(temp, recog.get_arena()); } 
					}
					}
					recog.base.set_state(68); 
					recog.err_handler.sync(&mut recog.base)?;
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
				recog.base.set_state(70);
				recog.base.match_token(LabelKinds_T__10,&mut recog.err_handler)?;
				recog.base.set_state(71);
				let tmp = recog.wildcards()?;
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
		self.expr_rec(0)
	}

	fn expr_rec(&mut self, _p: i32) -> Result<&'arena ExprContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::check_thread_stack!(self.expr_rec(_p));
        dbt_antlr_runtime::parse_rule!(rec recog = self, _parentctx, _parentState, ExprContext<TF::Tok>, RULE_expr, 4, |_parentctx| ExprContextExt::create(recog.get_arena(), _parentctx, recog.get_state()); _p; {
        let _local_ctx_fn = |recog: &Self| -> &'arena ExprContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let _startState = 4;
        let mut _alt: i32;
		/*------- Outer Most Alt 1 -------*/
		{
		{
		recog.base.set_state(75);
		let tmp = recog.atom()?;
		unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<ExprContext<TF::Tok>>().unwrap().value = Some(tmp); } 
		}
		let tmp = recog.input.lt(-1);
		recog.base.with_mut_ctx(|ctx| { ctx.set_stop(tmp.map(|t| t as _)); });
		recog.base.set_state(85);
		recog.err_handler.sync(&mut recog.base)?;
		_alt = recog.get_interpreter().adaptive_predict(9,&mut recog.base)?;
		while { _alt!=2 && _alt!=INVALID_ALT } {
			if _alt==1 {
				recog.trigger_exit_rule_event()?;
				{
				recog.base.set_state(83);
				recog.err_handler.sync(&mut recog.base)?;
				match recog.get_interpreter().adaptive_predict(8,&mut recog.base)? {
					1 =>{
						{
						/*recRuleAltStartAction*/
						let tmp = ExprContextExt::create(recog.get_arena(), _parentctx, _parentState)?;
						let _prevctx = recog.push_new_recursion_context(tmp.into(), _startState, RULE_expr)?;
						recog.base.with_mut_ctx(|ctx| {
						ctx.as_rule_context_mut::<ExprContext<TF::Tok>>().unwrap().left = Some(_prevctx.as_rule_context().unwrap());
						});

						recog.base.set_state(77);
						if !({recog.precpred(None, 3)}) {
							Err(ANTLRError::failed_predicate(&mut recog.base, Some("recog.precpred(None, 3)".to_owned()), None))?;
						}
						recog.base.set_state(78);
						let tmp = recog.base.match_token(LabelKinds_T__11,&mut recog.err_handler)?;
						unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<ExprContext<TF::Tok>>().unwrap().op = Some(tmp); } 
						recog.base.set_state(79);
						let tmp = recog.expr_rec(4)?;
						unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<ExprContext<TF::Tok>>().unwrap().right = Some(tmp); } 
						}
					}
				,
					2 =>{
						{
						/*recRuleAltStartAction*/
						let tmp = ExprContextExt::create(recog.get_arena(), _parentctx, _parentState)?;
						let _prevctx = recog.push_new_recursion_context(tmp.into(), _startState, RULE_expr)?;
						let arena = recog.get_arena();
						recog.base.with_mut_ctx(|ctx| {
						ctx.as_rule_context_mut::<ExprContext<TF::Tok>>().unwrap().operands.push(_prevctx.as_rule_context().unwrap(), arena);
						});

						recog.base.set_state(80);
						if !({recog.precpred(None, 2)}) {
							Err(ANTLRError::failed_predicate(&mut recog.base, Some("recog.precpred(None, 2)".to_owned()), None))?;
						}
						recog.base.set_state(81);
						recog.base.match_token(LabelKinds_T__4,&mut recog.err_handler)?;
						recog.base.set_state(82);
						let tmp = recog.expr_rec(3)?;
						unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<ExprContext<TF::Tok>>().unwrap().expr = Some(tmp); } 
						let temp = unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<ExprContext<TF::Tok>>().unwrap().expr.clone().unwrap() };
						unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<ExprContext<TF::Tok>>().unwrap().operands.push(temp, recog.get_arena()); } 
						}
					}

					_ => {}
				}
				} 
			}
			recog.base.set_state(87);
			recog.err_handler.sync(&mut recog.base)?;
			_alt = recog.get_interpreter().adaptive_predict(9,&mut recog.base)?;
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
	pub fn atom(&mut self,) -> Result<&'arena AtomContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, AtomContext<TF::Tok>, RULE_atom, 6, |_parentctx| AtomContextExt::create(recog.get_arena(), _parentctx, recog.get_state()); {
        let _local_ctx_fn = |recog: &Self| -> &'arena AtomContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		recog.base.set_state(94);
		recog.err_handler.sync(&mut recog.base)?;
		match recog.base.input.la(1) {
		    LabelKinds_INT  => {
		        /*------- Outer Most Alt 1 -------*/
		        {
		        recog.base.set_state(88);
		        recog.base.match_token(LabelKinds_INT,&mut recog.err_handler)?;
		        }}
		    LabelKinds_ID  => {
		        /*------- Outer Most Alt 2 -------*/
		        {
		        recog.base.set_state(89);
		        recog.base.match_token(LabelKinds_ID,&mut recog.err_handler)?;
		        }}
		    LabelKinds_T__12  => {
		        /*------- Outer Most Alt 3 -------*/
		        {
		        recog.base.set_state(90);
		        recog.base.match_token(LabelKinds_T__12,&mut recog.err_handler)?;
		        recog.base.set_state(91);
		        let tmp = recog.expr_rec(0)?;
		        unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<AtomContext<TF::Tok>>().unwrap().inner = Some(tmp); } 
		        recog.base.set_state(92);
		        recog.base.match_token(LabelKinds_T__13,&mut recog.err_handler)?;
		        }}
			_ => Err(ANTLRError::no_alt(&mut recog.base))?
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
	pub fn typeRef(&mut self,) -> Result<&'arena TypeRefContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::check_thread_stack!(self.typeRef());
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, TypeRefContext<TF::Tok>, RULE_typeRef, 8, |_parentctx| TypeRefContextExt::create(recog.get_arena(), _parentctx, recog.get_state()); {
        let _local_ctx_fn = |recog: &Self| -> &'arena TypeRefContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		/*------- Outer Most Alt 1 -------*/
		{
		recog.base.set_state(96);
		let tmp = recog.base.match_token(LabelKinds_ID,&mut recog.err_handler)?;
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
	pub fn call(&mut self,depth: i32) -> Result<&'arena CallContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, CallContext<TF::Tok>, RULE_call, 10, |_parentctx| CallContextExt::create(recog.get_arena(), _parentctx, recog.get_state(), depth); {
        let _local_ctx_fn = |recog: &Self| -> &'arena CallContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		/*------- Outer Most Alt 1 -------*/
		{
		recog.base.set_state(99);
		let tmp = recog.base.match_token(LabelKinds_ID,&mut recog.err_handler)?;
		unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<CallContext<TF::Tok>>().unwrap().name = Some(tmp); } 
		recog.base.set_state(101);
		recog.err_handler.sync(&mut recog.base)?;
		_la = recog.base.input.la(1);
		if _la==LabelKinds_T__14 {
			{
			recog.base.set_state(100);
			recog.property()?;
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
	pub fn property(&mut self,) -> Result<&'arena PropertyContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, PropertyContext<TF::Tok>, RULE_property, 12, |_parentctx| PropertyContextExt::create(recog.get_arena(), _parentctx, recog.get_state()); {
        let _local_ctx_fn = |recog: &Self| -> &'arena PropertyContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		/*------- Outer Most Alt 1 -------*/
		{
		recog.base.set_state(103);
		recog.base.match_token(LabelKinds_T__14,&mut recog.err_handler)?;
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
	pub fn wildcards(&mut self,) -> Result<&'arena WildcardsContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, WildcardsContext<TF::Tok>, RULE_wildcards, 14, |_parentctx| WildcardsContextExt::create(recog.get_arena(), _parentctx, recog.get_state()); {
        let _local_ctx_fn = |recog: &Self| -> &'arena WildcardsContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		/*------- Outer Most Alt 1 -------*/
		{
		recog.base.set_state(105);
		let tmp = recog.base.match_wildcard(&mut recog.err_handler)?;
		unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<WildcardsContext<TF::Tok>>().unwrap().head = Some(tmp); } 
		recog.base.set_state(106);
		let tmp = recog.base.match_wildcard(&mut recog.err_handler)?;
		unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<WildcardsContext<TF::Tok>>().unwrap()._wild106 = Some(tmp); } 
		let temp = unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<WildcardsContext<TF::Tok>>().unwrap()._wild106.clone().unwrap() };
		unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<WildcardsContext<TF::Tok>>().unwrap().tail.push(temp, recog.get_arena()); } 
		recog.base.set_state(107);
		let tmp = recog.base.match_wildcard(&mut recog.err_handler)?;
		unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<WildcardsContext<TF::Tok>>().unwrap()._wild107 = Some(tmp); } 
		let temp = unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<WildcardsContext<TF::Tok>>().unwrap()._wild107.clone().unwrap() };
		unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<WildcardsContext<TF::Tok>>().unwrap().tail.push(temp, recog.get_arena()); } 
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
static _serializedATN: [u32; 1462] = [
    1346458702, 3, 16909060, 29, 18, 110, 120, 3, 4, 12, 8, 29, 770, 799, 
    600, 1399, 15, 1414, 8, 1434, 12, 1446, 8, 1454, 8, 1462, 6, 1422, 12, 
    2, 0, 8, 0, 1, 4294967295, 4294967295, 7, 0, 16, 1, 0, 4294967295, 4294967295, 
    2, 1, 8, 1, 1, 4294967295, 4294967295, 7, 1, 16, 2, 0, 4294967295, 4294967295, 
    2, 2, 12, 2, 1, 4294967295, 4294967295, 7, 2, 16, 3, 0, 4294967295, 
    4294967295, 2, 3, 8, 3, 1, 4294967295, 4294967295, 7, 3, 16, 4, 0, 4294967295, 
    4294967295, 2, 4, 8, 4, 1, 4294967295, 4294967295, 7, 4, 16, 5, 0, 4294967295, 
    4294967295, 2, 5, 8, 5, 1, 4294967295, 4294967295, 7, 5, 16, 6, 0, 4294967295, 
    4294967295, 2, 6, 8, 6, 1, 4294967295, 4294967295, 7, 6, 16, 7, 0, 4294967295, 
    4294967295, 2, 7, 8, 7, 1, 4294967295, 4294967295, 7, 7, 16, 8, 0, 4294967295, 
    4294967295, 1, 0, 8, 8, 1, 4294967295, 4294967295, 1, 0, 32, 9, 1, 4294967295, 
    4294967295, 1, 0, 8, 10, 1, 4294967295, 4294967295, 5, 0, 8, 11, 1, 
    20, 4294967295, 8, 0, 8, 12, 1, 4294967295, 4294967295, 10, 0, 8, 13, 
    2, 4294967295, 4294967295, 12, 0, 8, 15, 1, 4294967295, 23, 9, 0, 8, 
    16, 1, 4294967295, 4294967295, 1, 0, 32, 17, 1, 4294967295, 4294967295, 
    1, 0, 32, 18, 1, 4294967295, 4294967295, 1, 0, 8, 19, 1, 4294967295, 
    4294967295, 1, 1, 32, 20, 1, 4294967295, 4294967295, 1, 1, 32, 21, 1, 
    4294967295, 4294967295, 1, 1, 8, 22, 1, 4294967295, 4294967295, 1, 1, 
    32, 23, 1, 4294967295, 4294967295, 1, 1, 32, 24, 1, 4294967295, 4294967295, 
    1, 1, 32, 25, 1, 4294967295, 4294967295, 5, 1, 8, 26, 1, 34, 4294967295, 
    8, 1, 8, 27, 1, 4294967295, 4294967295, 10, 1, 8, 28, 2, 4294967295, 
    4294967295, 12, 1, 8, 30, 1, 4294967295, 37, 9, 1, 8, 31, 1, 4294967295, 
    4294967295, 1, 1, 32, 32, 1, 4294967295, 4294967295, 1, 1, 8, 33, 1, 
    4294967295, 4294967295, 1, 1, 32, 34, 1, 4294967295, 4294967295, 1, 
    1, 32, 35, 1, 4294967295, 4294967295, 5, 1, 8, 36, 1, 43, 4294967295, 
    8, 1, 8, 37, 1, 4294967295, 4294967295, 10, 1, 8, 38, 2, 4294967295, 
    4294967295, 12, 1, 8, 40, 1, 4294967295, 46, 9, 1, 8, 41, 1, 4294967295, 
    4294967295, 1, 1, 8, 42, 1, 4294967295, 4294967295, 1, 1, 32, 43, 1, 
    4294967295, 4294967295, 1, 1, 32, 44, 1, 4294967295, 4294967295, 1, 
    1, 32, 45, 1, 4294967295, 4294967295, 5, 1, 8, 46, 1, 52, 4294967295, 
    8, 1, 8, 47, 1, 4294967295, 4294967295, 10, 1, 8, 48, 2, 4294967295, 
    4294967295, 12, 1, 8, 50, 1, 4294967295, 55, 9, 1, 8, 51, 1, 4294967295, 
    4294967295, 1, 1, 32, 52, 1, 4294967295, 4294967295, 1, 1, 8, 53, 1, 
    4294967295, 4294967295, 1, 1, 32, 54, 1, 4294967295, 4294967295, 1, 
    1, 32, 55, 1, 4294967295, 4294967295, 3, 1, 8, 56, 2, 61, 4294967295, 
    8, 1, 8, 58, 1, 4294967295, 4294967295, 1, 1, 32, 59, 1, 4294967295, 
    4294967295, 3, 1, 8, 60, 2, 64, 4294967295, 8, 1, 8, 62, 1, 4294967295, 
    4294967295, 1, 1, 32, 63, 1, 4294967295, 4294967295, 4, 1, 8, 64, 1, 
    67, 4294967295, 8, 1, 8, 65, 1, 4294967295, 4294967295, 11, 1, 8, 66, 
    2, 4294967295, 4294967295, 12, 1, 8, 68, 1, 4294967295, 68, 1, 1, 32, 
    69, 1, 4294967295, 4294967295, 1, 1, 8, 70, 1, 4294967295, 4294967295, 
    3, 1, 8, 71, 8, 73, 4294967295, 8, 1, 8, 79, 1, 4294967295, 4294967295, 
    1, 2, 72, 80, 1, 4294967295, 4294967295, 1, 2, 8, 81, 1, 4294967295, 
    4294967295, 1, 2, 8, 82, 1, 4294967295, 4294967295, 1, 2, 72, 83, 1, 
    4294967295, 4294967295, 1, 2, 32, 84, 1, 4294967295, 4294967295, 1, 
    2, 8, 85, 1, 4294967295, 4294967295, 1, 2, 72, 86, 1, 4294967295, 4294967295, 
    1, 2, 32, 87, 1, 4294967295, 4294967295, 1, 2, 8, 88, 1, 4294967295, 
    4294967295, 5, 2, 8, 89, 2, 84, 4294967295, 8, 2, 8, 91, 1, 4294967295, 
    4294967295, 10, 2, 10, 92, 2, 4294967295, 4294967295, 12, 2, 8, 94, 
    1, 4294967295, 87, 9, 2, 8, 95, 1, 4294967295, 4294967295, 1, 3, 32, 
    96, 1, 4294967295, 4294967295, 1, 3, 32, 97, 1, 4294967295, 4294967295, 
    1, 3, 32, 98, 1, 4294967295, 4294967295, 1, 3, 8, 99, 1, 4294967295, 
    4294967295, 1, 3, 32, 100, 1, 4294967295, 4294967295, 1, 3, 8, 101, 
    1, 4294967295, 4294967295, 3, 3, 8, 102, 3, 95, 4294967295, 8, 3, 8, 
    105, 1, 4294967295, 4294967295, 1, 4, 32, 106, 1, 4294967295, 4294967295, 
    1, 4, 72, 107, 1, 4294967295, 4294967295, 1, 4, 8, 108, 1, 4294967295, 
    4294967295, 1, 5, 32, 109, 1, 4294967295, 4294967295, 1, 5, 8, 110, 
    1, 4294967295, 4294967295, 3, 5, 8, 111, 2, 102, 4294967295, 8, 5, 8, 
    113, 1, 4294967295, 4294967295, 1, 6, 32, 114, 1, 4294967295, 4294967295, 
    1, 6, 8, 115, 1, 4294967295, 4294967295, 1, 7, 32, 116, 1, 4294967295, 
    4294967295, 1, 7, 32, 117, 1, 4294967295, 4294967295, 1, 7, 32, 118, 
    1, 4294967295, 4294967295, 1, 7, 8, 119, 1, 4294967295, 4294967295, 
    1, 7, 0, 120, 0, 4294967295, 4294967295, 1, 16, 0, 0, 0, 1, 72, 0, 0, 
    0, 1, 74, 0, 0, 0, 1, 94, 0, 0, 0, 1, 96, 0, 0, 0, 1, 99, 0, 0, 0, 1, 
    103, 0, 0, 0, 1, 105, 0, 0, 0, 3, 2, 1, 21, 0, 5, 18, 1, 0, 0, 3, 2, 
    1, 20, 0, 1, 17, 0, 0, 0, 1, 23, 0, 0, 0, 1, 19, 0, 0, 0, 1, 22, 0, 
    0, 0, 1, 24, 0, 0, 0, 1, 21, 0, 0, 0, 5, 25, 1, 0, 0, 5, 26, 4294967295, 
    0, 0, 1, 1, 0, 0, 0, 5, 28, 16, 0, 0, 5, 29, 2, 0, 0, 3, 4, 2, 73, 0, 
    5, 35, 16, 0, 0, 5, 32, 3, 0, 0, 5, 34, 16, 0, 0, 1, 31, 0, 0, 0, 1, 
    37, 0, 0, 0, 1, 33, 0, 0, 0, 1, 36, 0, 0, 0, 1, 38, 0, 0, 0, 1, 35, 
    0, 0, 0, 5, 39, 4, 0, 0, 3, 8, 4, 73, 0, 7, 44, 0, 0, 0, 7, 43, 0, 0, 
    0, 1, 41, 0, 0, 0, 1, 46, 0, 0, 0, 1, 42, 0, 0, 0, 1, 45, 0, 0, 0, 1, 
    47, 0, 0, 0, 1, 44, 0, 0, 0, 3, 6, 3, 73, 0, 5, 49, 7, 0, 0, 8, 53, 
    1, 0, 0, 8, 52, 2, 0, 0, 1, 50, 0, 0, 0, 1, 55, 0, 0, 0, 1, 51, 0, 0, 
    0, 1, 54, 0, 0, 0, 1, 73, 0, 0, 0, 1, 53, 0, 0, 0, 5, 57, 8, 0, 0, 3, 
    10, 5, 73, 0, 5, 60, 9, 0, 0, 5, 61, 16, 0, 0, 1, 59, 0, 0, 0, 1, 61, 
    0, 0, 0, 1, 63, 0, 0, 0, 5, 64, 17, 0, 0, 1, 62, 0, 0, 0, 1, 64, 0, 
    0, 0, 1, 73, 0, 0, 0, 5, 67, 10, 0, 0, 1, 65, 0, 0, 0, 1, 68, 0, 0, 
    0, 1, 66, 0, 0, 0, 1, 69, 0, 0, 0, 1, 73, 0, 0, 0, 5, 71, 11, 0, 0, 
    3, 14, 7, 73, 0, 1, 27, 0, 0, 0, 1, 30, 0, 0, 0, 1, 40, 0, 0, 0, 1, 
    48, 0, 0, 0, 1, 56, 0, 0, 0, 1, 58, 0, 0, 0, 1, 66, 0, 0, 0, 1, 70, 
    0, 0, 0, 1, 3, 0, 0, 0, 6, 75, 2, 4294967295, 0, 3, 6, 3, 76, 0, 1, 
    85, 0, 0, 0, 10, 78, 3, 0, 0, 5, 79, 12, 0, 0, 3, 4, 2, 84, 4, 10, 81, 
    2, 0, 0, 5, 82, 5, 0, 0, 3, 4, 2, 84, 3, 1, 77, 0, 0, 0, 1, 80, 0, 0, 
    0, 1, 87, 0, 0, 0, 1, 83, 0, 0, 0, 1, 86, 0, 0, 0, 1, 5, 0, 0, 0, 1, 
    85, 0, 0, 0, 5, 95, 17, 0, 0, 5, 95, 16, 0, 0, 5, 91, 13, 0, 0, 3, 4, 
    2, 92, 0, 5, 93, 14, 0, 0, 1, 95, 0, 0, 0, 1, 88, 0, 0, 0, 1, 89, 0, 
    0, 0, 1, 90, 0, 0, 0, 1, 7, 0, 0, 0, 5, 97, 16, 0, 0, 6, 98, 4, 4294967295, 
    0, 1, 9, 0, 0, 0, 5, 101, 16, 0, 0, 3, 12, 6, 102, 0, 1, 100, 0, 0, 
    0, 1, 102, 0, 0, 0, 1, 11, 0, 0, 0, 5, 104, 15, 0, 0, 1, 13, 0, 0, 0, 
    9, 106, 0, 0, 0, 9, 107, 0, 0, 0, 9, 108, 0, 0, 0, 1, 15, 0, 0, 0, 0, 
    1, 1, 0, 2, 1, 2, 1, 2, 2, 3, 1, 1, 4, 2, 5, 6, 1, 1, 7, 7, 1, 1, 96, 
    0, 0, 0, 130, 0, 0, 0, 2, 0, 0, 0, 21, 35, 44, 53, 60, 63, 68, 72, 83, 
    85, 94, 101, 0, 2, 4, 6, 8, 10, 12, 14, 1, 3, 5, 7, 9, 11, 13, 15
];