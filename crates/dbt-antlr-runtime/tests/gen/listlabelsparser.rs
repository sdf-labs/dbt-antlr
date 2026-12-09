// Generated from ListLabels.g4 by dbt-antlr 0.15
use dbt_antlr_runtime::prelude::*;
use dbt_antlr_runtime::atn::ParserATNSimulatorManager as ATNSimulatorManager;
dbt_antlr_runtime::check_version!("0","15");
pub const ListLabels_T__0:i32=1; 
pub const ListLabels_T__1:i32=2; 
pub const ListLabels_T__2:i32=3; 
pub const ListLabels_T__3:i32=4; 
pub const ListLabels_T__4:i32=5; 
pub const ListLabels_T__5:i32=6; 
pub const ListLabels_T__6:i32=7; 
pub const ListLabels_T__7:i32=8; 
pub const ListLabels_T__8:i32=9; 
pub const ListLabels_T__9:i32=10; 
pub const ListLabels_ID:i32=11; 
pub const ListLabels_INT:i32=12; 
pub const ListLabels_WS:i32=13;
pub const ListLabels_EOF:i32=EOF;
pub const RULE_file:usize = 0; 
pub const RULE_item:usize = 1; 
pub const RULE_sum:usize = 2; 
pub const RULE_power:usize = 3; 
pub const RULE_wilds:usize = 4;
pub const ruleNames: [&'static str; 5] = [
    "file", "item", "sum", "power", "wilds"
];

pub const _LITERAL_NAMES: [Option<&'static str>;11] = [
	None, Some("','"), Some("';'"), Some("'='"), Some("'|'"), Some("'+'"), 
	Some("'-'"), Some("'@'"), Some("'*'"), Some("'^'"), Some("'['")
];
pub const _SYMBOLIC_NAMES: [Option<&'static str>;14]  = [
	None, None, None, None, None, None, None, None, None, None, None, Some("ID"), 
	Some("INT"), Some("WS")
];

static VOCABULARY: LazyLock<Box<dyn Vocabulary>> = LazyLock::new(|| Box::new(VocabularyImpl::new(_LITERAL_NAMES.iter(), _SYMBOLIC_NAMES.iter(), None)));

pub type BaseParserType<'input, 'arena, Input, TF> = BaseParser<'input, 'arena, ListLabelsParserExt<'input, 'arena>, ListLabelsParserNodeKind, Input, TF>;
pub fn parser_simulator_manager() -> &'static ATNSimulatorManager { &ATN_SIMULATOR_MANAGER }

pub struct ListLabelsParser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
	base: BaseParserType<'input, 'arena, Input, TF>,
    err_handler: ErrorStrategyDelegate<'input, 'arena, TF, BaseParserType<'input, 'arena, Input, TF>>,
}

impl<'input, 'arena, Input, TF> ListLabelsParser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    fn with_delegate(arena: &'arena Arena, input: Input, err_handler: ErrorStrategyDelegate<'input, 'arena, TF, BaseParserType<'input, 'arena, Input, TF>>) -> Self {
		Self {
			base: BaseParser::new_base_parser(
				arena, input,
				ListLabelsParserExt {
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
        L: ParseTreeListener<'arena, ListLabelsParserNodeKind, TF::Tok> + 'static,
    {
        let id = ListenerId::new(&listener);
        self.base.add_dyn_parse_listener(listener);
        id
    }
}
pub struct ListLabelsTreeWalker;
impl ListLabelsTreeWalker
{
    pub fn walk<'input, 'arena, Tok, L, T>(
        listener: Box<L>,
        tree: &'arena T,
    ) -> Result<Box<L>, ANTLRError>
    where
        'input: 'arena,
        L: ParseTreeListener<'arena, ListLabelsParserNodeKind, Tok> + 'static,
        T: NodeInner<'input, 'arena, ListLabelsParserNodeKind, Tok>,
        Tok: Token + 'input,
    {
        let listener_ptr = Box::into_raw(listener);
        let listener = unsafe { Box::from_raw(listener_ptr as *mut <ListLabelsParserNodeKind as NodeKindType<Tok>>::Listener) };
        let listener = ParseTreeWalker::walk(listener, tree.as_node())?;
        Ok(unsafe { Box::from_raw(Box::into_raw(listener) as *mut L) } )
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u16)]
pub enum ListLabelsParserNodeKind {
    Error = 0,
    Terminal = 1,
    FileContext = 2,
    ItemContext = 3,
    SumContext = 4,
    PowerContext = 5,
    WildsContext = 6,
}
pub type ListLabelsParserNode<'input, 'arena, Tok = CommonToken<'input>> = TreeNode<'input, 'arena, ListLabelsParserNodeKind, Tok>;

dbt_antlr_runtime::impl_deref! { parser => ListLabelsParser }
dbt_antlr_runtime::impl_node_kind! { ListLabelsParserNodeKind {
    ItemContext(ItemContextAll), PowerContext(PowerContextAll), ; FileContext(), SumContext(), WildsContext(), 
    }; 
}

pub struct ListLabelsParserExt<'input, 'arena> {
	_pd: PhantomData<(&'input str, &'arena ())>,
}

impl<'input, 'arena> ListLabelsParserExt<'input, 'arena> {
}

dbt_antlr_runtime::impl_parser_recog! { ListLabelsParserExt, ListLabelsParserNodeKind, "ListLabels.g4"; sempred (ListLabelsParserNode<'input, 'arena, TF::Tok>, ListLabelsParser) { 0 => file_sempred,
2 => sum_sempred,
3 => power_sempred, } }

impl<'input, 'arena, Input, TF> ListLabelsParser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
	fn file_sempred(_ctx: Option<&'arena FileContext<'input, 'arena, TF::Tok>>, pred_index:i32, recog: &mut <Self as Deref>::Target) -> bool
	 {
		match pred_index {
	        0 => {
			recog.ctx().unwrap().as_rule_context::<FileContext<TF::Tok>>().unwrap().tags.len() < 1000
		    }
		    _ => true
		}
	}

	fn sum_sempred(_ctx: Option<&'arena SumContext<'input, 'arena, TF::Tok>>, pred_index:i32, recog: &mut <Self as Deref>::Target) -> bool
	 {
		match pred_index {
	        1 => {
			recog.precpred(None, 3)
		    }
	        2 => {
			recog.precpred(None, 2)
		    }
		    _ => true
		}
	}

	fn power_sempred(_ctx: Option<&'arena PowerContext<'input, 'arena, TF::Tok>>, pred_index:i32, recog: &mut <Self as Deref>::Target) -> bool
	 {
		match pred_index {
	        3 => {
			recog.precpred(None, 2)
		    }
		    _ => true
		}
	}
}
//------------------- file ----------------
pub type FileContextAll<'input, 'arena, Tok = CommonToken<'input>> = FileContext<'input, 'arena, Tok>;

pub type FileContext<'input, 'arena, Tok = CommonToken<'input>> = BaseParserRuleContext<'input, 'arena, FileContextExt<'input, 'arena, Tok>, ListLabelsParserNodeKind, Tok>;
#[derive(Debug)]
pub struct FileContextExt<'input: 'arena, 'arena, Tok: Token + 'input = CommonToken<'input>> {
	pub item: Option<&'arena ItemContextAll<'input, 'arena, Tok>>,
	pub items: ArenaList<'arena, &'arena ItemContextAll<'input, 'arena, Tok>>,
	pub ID: Option<&'arena Tok>,
	pub tags: ArenaList<'arena, &'arena Tok>,
    ph: PhantomData<(&'arena (), &'input Tok)>,
}

dbt_antlr_runtime::impl_ctx! { @plain ListLabelsParserNodeKind::FileContext, FileContextExt, RULE_file }

impl<'input: 'arena, 'arena, Tok: Token + 'input> FileContextExt<'input, 'arena, Tok>{
	fn create(arena: &'arena Arena, parent: Option<&'arena ListLabelsParserNode<'input, 'arena, Tok>>, invoking_state: i32) -> Result<&'arena mut ListLabelsParserNode<'input, 'arena, Tok>, ANTLRError>
    {
        BaseParserRuleContext::create(arena, parent, invoking_state, FileContextExt {
				ID: None, 
				tags: ArenaList::new(), 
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
    /// Retrieves first TerminalNode corresponding to token EOF
    /// Returns `None` if there is no child corresponding to token EOF
    fn EOF(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    fn item_all(&self) -> Vec<&'arena ItemContextAll<'input, 'arena, Tok>>;
    fn item(&self, i: usize) -> Option<&'arena ItemContextAll<'input, 'arena, Tok>>;
    /// Retrieves all `TerminalNode`s corresponding to token ID in current rule
    fn ID_all(&self) -> Vec<&'arena TerminalNode<'input, 'arena, Tok>>;
    /// Retrieves 'i'th TerminalNode corresponding to token ID, starting from 0.
    /// Returns `None` if number of children corresponding to token ID is less than or equal to `i`.
    fn ID(&self, i: usize) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> FileContextAttrs<'input, 'arena, Tok> for FileContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    /// Retrieves first TerminalNode corresponding to token EOF
    /// Returns `None` if there is no child corresponding to token EOF
    fn EOF(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ListLabels_EOF, 0)
    }
    fn item_all(&self) -> Vec<&'arena ItemContextAll<'input, 'arena, Tok>> {
        self.children_of_type().collect()
    }
    fn item(&self, i: usize) -> Option<&'arena ItemContextAll<'input, 'arena, Tok>> {
        self.child_of_type(i)
    }
    /// Retrieves all `TerminalNode`s corresponding to token ID in current rule
    fn ID_all(&self) -> Vec<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.tokens_of_type(ListLabels_ID).collect()
    }
    /// Retrieves 'i'th TerminalNode corresponding to token ID, starting from 0.
    /// Returns `None` if number of children corresponding to token ID is less than or equal to `i`.
    fn ID(&self, i: usize) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ListLabels_ID, i)
    }
}

impl<'input, 'arena, Input, TF> ListLabelsParser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
	pub fn file(&mut self,) -> Result<&'arena FileContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::check_thread_stack!(self.file());
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, FileContext<TF::Tok>, RULE_file, 0, |_parentctx| FileContextExt::create(recog.get_arena(), _parentctx, recog.get_state()); {
        let _local_ctx_fn = |recog: &Self| -> &'arena FileContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
        let mut _alt: i32;
		/*------- Outer Most Alt 1 -------*/
		{
		recog.base.set_state(10);
		let tmp = recog.item()?;
		unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<FileContext<TF::Tok>>().unwrap().item = Some(tmp); } 
		let temp = unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<FileContext<TF::Tok>>().unwrap().item.clone().unwrap() };
		unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<FileContext<TF::Tok>>().unwrap().items.push(temp, recog.get_arena()); } 
		recog.base.set_state(15);
		recog.err_handler.sync(&mut recog.base)?;
		_la = recog.base.input.la(1);
		while _la==ListLabels_T__0 {
			{
			{
			recog.base.set_state(11);
			recog.base.match_token(ListLabels_T__0,&mut recog.err_handler)?;
			recog.base.set_state(12);
			let tmp = recog.item()?;
			unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<FileContext<TF::Tok>>().unwrap().item = Some(tmp); } 
			let temp = unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<FileContext<TF::Tok>>().unwrap().item.clone().unwrap() };
			unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<FileContext<TF::Tok>>().unwrap().items.push(temp, recog.get_arena()); } 
			}
			}
			recog.base.set_state(17);
			recog.err_handler.sync(&mut recog.base)?;
			_la = recog.base.input.la(1);
		}
		recog.base.set_state(18);
		recog.base.match_token(ListLabels_T__1,&mut recog.err_handler)?;
		recog.base.set_state(22);
		recog.err_handler.sync(&mut recog.base)?;
		_alt = recog.get_interpreter().adaptive_predict(1,&mut recog.base)?;
		while { _alt!=2 && _alt!=INVALID_ALT } {
			if _alt==1 {
				{
				{
				recog.base.set_state(19);
				let tmp = recog.base.match_token(ListLabels_ID,&mut recog.err_handler)?;
				unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<FileContext<TF::Tok>>().unwrap().ID = Some(tmp); } 
				let temp = unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<FileContext<TF::Tok>>().unwrap().ID.clone().unwrap() };
				unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<FileContext<TF::Tok>>().unwrap().tags.push(temp, recog.get_arena()); } 
				}
				} 
			}
			recog.base.set_state(24);
			recog.err_handler.sync(&mut recog.base)?;
			_alt = recog.get_interpreter().adaptive_predict(1,&mut recog.base)?;
		}
		recog.base.set_state(25);
		if !({recog.ctx().unwrap().as_rule_context::<FileContext<TF::Tok>>().unwrap().tags.len() < 1000}) {
			Err(ANTLRError::failed_predicate(&mut recog.base, Some("$tags.len() < 1000".to_owned()), None))?;
		}
		recog.base.set_state(26);
		recog.base.match_token(ListLabels_EOF,&mut recog.err_handler)?;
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
	PairContext(PairContext<'input, 'arena, Tok>),
	SignedContext(SignedContext<'input, 'arena, Tok>),
	WildContext(WildContext<'input, 'arena, Tok>),
    Error(ItemContext<'input, 'arena, Tok>)
}

dbt_antlr_runtime::impl_rule_context! { ItemContextAll { } { PairContext, SignedContext, WildContext, Error, } }
dbt_antlr_runtime::impl_parser_rule_context! { ItemContextAll { } { PairContext, SignedContext, WildContext, Error, } }
dbt_antlr_runtime::impl_node_inner! { ListLabelsParserNodeKind::ItemContext::ItemContextAll { PairContext, SignedContext, WildContext, Error, } }

impl<'input, 'arena, Tok> Deref for ItemContextAll<'input, 'arena, Tok>
where
    'input: 'arena,
    Tok: Token + 'input,
{
	type Target = dyn ItemContextAttrs<'input, 'arena, Tok> + 'arena;
	fn deref(&self) -> &Self::Target{
		use ItemContextAll::*;
		match self{
			PairContext(inner) => inner,
			SignedContext(inner) => inner,
			WildContext(inner) => inner,
            Error(inner) => inner
		}
	}
}

pub type ItemContext<'input, 'arena, Tok = CommonToken<'input>> = BaseParserRuleContext<'input, 'arena, ItemContextExt<'input, 'arena, Tok>, ListLabelsParserNodeKind, Tok>;
#[derive(Debug)]
pub struct ItemContextExt<'input: 'arena, 'arena, Tok: Token + 'input = CommonToken<'input>> {
    ph: PhantomData<(&'arena (), &'input Tok)>,
}

dbt_antlr_runtime::impl_ctx! { @labeled ListLabelsParserNodeKind::ItemContext, ItemContextAll, ItemContextExt, RULE_item }
impl<'input: 'arena, 'arena, Tok: Token + 'input> ItemContextExt<'input, 'arena, Tok>{
	fn create(arena: &'arena Arena, parent: Option<&'arena ListLabelsParserNode<'input, 'arena, Tok>>, invoking_state: i32) -> Result<&'arena mut ListLabelsParserNode<'input, 'arena, Tok>, ANTLRError>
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

pub type PairContext<'input, 'arena, Tok = CommonToken<'input>> = BaseParserRuleContext<'input, 'arena, PairContextExt<'input, 'arena, Tok>, ListLabelsParserNodeKind, Tok>;

pub trait PairContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
	/// Retrieves first TerminalNode corresponding to token ID
	/// Returns `None` if there is no child corresponding to token ID
	fn ID(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
	fn sum_all(&self) -> Vec<&'arena SumContextAll<'input, 'arena, Tok>>;
	fn sum(&self, i: usize) -> Option<&'arena SumContextAll<'input, 'arena, Tok>>;
}

impl<'input: 'arena, 'arena, Tok: Token + 'input> PairContextAttrs<'input, 'arena, Tok> for PairContext<'input, 'arena, Tok>
{
    /// Retrieves first TerminalNode corresponding to token ID
    /// Returns `None` if there is no child corresponding to token ID
    fn ID(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ListLabels_ID, 0)
    }
    fn sum_all(&self) -> Vec<&'arena SumContextAll<'input, 'arena, Tok>> {
        self.children_of_type().collect()
    }
    fn sum(&self, i: usize) -> Option<&'arena SumContextAll<'input, 'arena, Tok>> {
        self.child_of_type(i)
    }
}
#[derive(Debug)]
pub struct PairContextExt<'input: 'arena, 'arena, Tok: Token + 'input = CommonToken<'input>> {
	base: ItemContextExt<'input, 'arena, Tok>,
	pub key: Option<&'arena Tok>,
	pub sum: Option<&'arena SumContextAll<'input, 'arena, Tok>>,
	pub values: ArenaList<'arena, &'arena SumContextAll<'input, 'arena, Tok>>,
    pd: PhantomData<(&'arena (), &'input Tok)>
}

dbt_antlr_runtime::impl_ctx! { @alt ListLabelsParserNodeKind::ItemContext, ItemContextAll::PairContext, PairContextExt, RULE_item }

impl<'input, 'arena, Tok> ItemContextAttrs<'input, 'arena, Tok> for PairContext<'input, 'arena, Tok>
where
    'input: 'arena,
    Tok: Token + 'input,
{
}

impl<'input: 'arena, 'arena, Tok: Token + 'input> PairContextExt<'input, 'arena, Tok> {
	fn new(base: ItemContextExt<'input, 'arena, Tok>) -> Self {
        Self {
            base,
            key:None, 
            sum:None, 
            values: ArenaList::new(), 
            pd: PhantomData
        }
    }

	fn copy_from(src: &mut ListLabelsParserNode<'input, 'arena, Tok>) {
        let invoking_state = src.get_invoking_state();
        let ctx = {
            let Some(base_ctx): Option<&mut ItemContext<'input, 'arena, Tok>> = src.as_rule_context_mut() else {
                panic!("invalid node type for copy_from!");
            };
            let tmp = unsafe { std::ptr::read(base_ctx) };
            ItemContextAll::PairContext(tmp.morph(|ext_src| Self::new(ext_src)))
        };
let _old = std::mem::replace(dbt_antlr_runtime::cast_unchecked!(src => mut ItemContextAll<'input, 'arena, Tok>), ctx);
        std::mem::forget(_old);
        src.set_invoking_state(invoking_state);
        src.node_tag = <Self as CustomRuleContext<'input, 'arena, Tok>>::node_tag();
	}
}

pub type SignedContext<'input, 'arena, Tok = CommonToken<'input>> = BaseParserRuleContext<'input, 'arena, SignedContextExt<'input, 'arena, Tok>, ListLabelsParserNodeKind, Tok>;

pub trait SignedContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
	fn power(&self) -> Option<&'arena PowerContextAll<'input, 'arena, Tok>>;
}

impl<'input: 'arena, 'arena, Tok: Token + 'input> SignedContextAttrs<'input, 'arena, Tok> for SignedContext<'input, 'arena, Tok>
{
    fn power(&self) -> Option<&'arena PowerContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
}
#[derive(Debug)]
pub struct SignedContextExt<'input: 'arena, 'arena, Tok: Token + 'input = CommonToken<'input>> {
	base: ItemContextExt<'input, 'arena, Tok>,
	pub s5: Option<&'arena Tok>,
	pub signs: ArenaList<'arena, &'arena Tok>,
	pub s6: Option<&'arena Tok>,
	pub _tset79: Option<&'arena Tok>,
    pd: PhantomData<(&'arena (), &'input Tok)>
}

dbt_antlr_runtime::impl_ctx! { @alt ListLabelsParserNodeKind::ItemContext, ItemContextAll::SignedContext, SignedContextExt, RULE_item }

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
            s5:None, s6:None, _tset79:None, 
            signs: ArenaList::new(), 
            pd: PhantomData
        }
    }

	fn copy_from(src: &mut ListLabelsParserNode<'input, 'arena, Tok>) {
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

pub type WildContext<'input, 'arena, Tok = CommonToken<'input>> = BaseParserRuleContext<'input, 'arena, WildContextExt<'input, 'arena, Tok>, ListLabelsParserNodeKind, Tok>;

pub trait WildContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
}

impl<'input: 'arena, 'arena, Tok: Token + 'input> WildContextAttrs<'input, 'arena, Tok> for WildContext<'input, 'arena, Tok>
{
}
#[derive(Debug)]
pub struct WildContextExt<'input: 'arena, 'arena, Tok: Token + 'input = CommonToken<'input>> {
	base: ItemContextExt<'input, 'arena, Tok>,
	pub any: Option<&'arena Tok>,
	pub _wild47: Option<&'arena Tok>,
	pub picks: ArenaList<'arena, &'arena Tok>,
	pub _wild48: Option<&'arena Tok>,
    pd: PhantomData<(&'arena (), &'input Tok)>
}

dbt_antlr_runtime::impl_ctx! { @alt ListLabelsParserNodeKind::ItemContext, ItemContextAll::WildContext, WildContextExt, RULE_item }

impl<'input, 'arena, Tok> ItemContextAttrs<'input, 'arena, Tok> for WildContext<'input, 'arena, Tok>
where
    'input: 'arena,
    Tok: Token + 'input,
{
}

impl<'input: 'arena, 'arena, Tok: Token + 'input> WildContextExt<'input, 'arena, Tok> {
	fn new(base: ItemContextExt<'input, 'arena, Tok>) -> Self {
        Self {
            base,
            any:None, _wild47:None, _wild48:None, 
            picks: ArenaList::new(), 
            pd: PhantomData
        }
    }

	fn copy_from(src: &mut ListLabelsParserNode<'input, 'arena, Tok>) {
        let invoking_state = src.get_invoking_state();
        let ctx = {
            let Some(base_ctx): Option<&mut ItemContext<'input, 'arena, Tok>> = src.as_rule_context_mut() else {
                panic!("invalid node type for copy_from!");
            };
            let tmp = unsafe { std::ptr::read(base_ctx) };
            ItemContextAll::WildContext(tmp.morph(|ext_src| Self::new(ext_src)))
        };
let _old = std::mem::replace(dbt_antlr_runtime::cast_unchecked!(src => mut ItemContextAll<'input, 'arena, Tok>), ctx);
        std::mem::forget(_old);
        src.set_invoking_state(invoking_state);
        src.node_tag = <Self as CustomRuleContext<'input, 'arena, Tok>>::node_tag();
	}
}

impl<'input, 'arena, Input, TF> ListLabelsParser<'input, 'arena, Input, TF>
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
		recog.base.set_state(50);
		recog.err_handler.sync(&mut recog.base)?;
		match recog.base.input.la(1) {
		    ListLabels_ID  => {
		        /*------- Outer Most Alt 1 -------*/
		        recog.base.with_mut_ctx(|ctx| {
		            PairContextExt::copy_from(ctx);
		        });
		        let _local_ctx_fn = |recog: &Self| -> &'arena PairContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		        {
		        recog.base.set_state(28);
		        let tmp = recog.base.match_token(ListLabels_ID,&mut recog.err_handler)?;
		        unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<PairContext<TF::Tok>>().unwrap().key = Some(tmp); } 
		        recog.base.set_state(29);
		        recog.base.match_token(ListLabels_T__2,&mut recog.err_handler)?;
		        recog.base.set_state(30);
		        let tmp = recog.sum_rec(0)?;
		        unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<PairContext<TF::Tok>>().unwrap().sum = Some(tmp); } 
		        let temp = unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<PairContext<TF::Tok>>().unwrap().sum.clone().unwrap() };
		        unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<PairContext<TF::Tok>>().unwrap().values.push(temp, recog.get_arena()); } 
		        recog.base.set_state(35);
		        recog.err_handler.sync(&mut recog.base)?;
		        _la = recog.base.input.la(1);
		        while _la==ListLabels_T__3 {
		        	{
		        	{
		        	recog.base.set_state(31);
		        	recog.base.match_token(ListLabels_T__3,&mut recog.err_handler)?;
		        	recog.base.set_state(32);
		        	let tmp = recog.sum_rec(0)?;
		        	unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<PairContext<TF::Tok>>().unwrap().sum = Some(tmp); } 
		        	let temp = unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<PairContext<TF::Tok>>().unwrap().sum.clone().unwrap() };
		        	unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<PairContext<TF::Tok>>().unwrap().values.push(temp, recog.get_arena()); } 
		        	}
		        	}
		        	recog.base.set_state(37);
		        	recog.err_handler.sync(&mut recog.base)?;
		        	_la = recog.base.input.la(1);
		        }
		        }}
		    ListLabels_T__4 |ListLabels_T__5  => {
		        /*------- Outer Most Alt 2 -------*/
		        recog.base.with_mut_ctx(|ctx| {
		            SignedContextExt::copy_from(ctx);
		        });
		        let _local_ctx_fn = |recog: &Self| -> &'arena SignedContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		        {
		        recog.base.set_state(39); 
		        recog.err_handler.sync(&mut recog.base)?;
		        _la = recog.base.input.la(1);
		        loop {
		        	{
		        	{
		        	recog.base.set_state(38);
		        	unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<SignedContext<TF::Tok>>().unwrap()._tset79 = recog.base.input.lt(1); }
		        	_la = recog.base.input.la(1);
		        	if { !(_la==ListLabels_T__4 || _la==ListLabels_T__5) } {
		        		let tmp = recog.err_handler.recover_inline(&mut recog.base)?;
		        		unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<SignedContext<TF::Tok>>().unwrap()._tset79 = Some(tmp); } 
		        	}
		        	else {
		        		if recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
		        		recog.err_handler.report_match(&mut recog.base);
		        		recog.base.consume(&mut recog.err_handler)?;
		        	}
		        	let temp = unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<SignedContext<TF::Tok>>().unwrap()._tset79.clone().unwrap() };
		        	unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<SignedContext<TF::Tok>>().unwrap().signs.push(temp, recog.get_arena()); } 
		        	}
		        	}
		        	recog.base.set_state(41); 
		        	recog.err_handler.sync(&mut recog.base)?;
		        	_la = recog.base.input.la(1);
		        	if !(_la==ListLabels_T__4 || _la==ListLabels_T__5) {break}
		        }
		        recog.base.set_state(43);
		        recog.power_rec(0)?;
		        }}
		    ListLabels_T__6  => {
		        /*------- Outer Most Alt 3 -------*/
		        recog.base.with_mut_ctx(|ctx| {
		            WildContextExt::copy_from(ctx);
		        });
		        let _local_ctx_fn = |recog: &Self| -> &'arena WildContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		        {
		        recog.base.set_state(44);
		        recog.base.match_token(ListLabels_T__6,&mut recog.err_handler)?;
		        recog.base.set_state(45);
		        let tmp = recog.base.match_wildcard(&mut recog.err_handler)?;
		        unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<WildContext<TF::Tok>>().unwrap().any = Some(tmp); } 
		        assert_ne!(if let Some(it) = &recog.ctx().unwrap().as_rule_context::<WildContext<TF::Tok>>().unwrap().any { it.get_text() } else { "null" } , "null");
		        recog.base.set_state(47);
		        let tmp = recog.base.match_wildcard(&mut recog.err_handler)?;
		        unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<WildContext<TF::Tok>>().unwrap()._wild47 = Some(tmp); } 
		        let temp = unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<WildContext<TF::Tok>>().unwrap()._wild47.clone().unwrap() };
		        unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<WildContext<TF::Tok>>().unwrap().picks.push(temp, recog.get_arena()); } 
		        recog.base.set_state(48);
		        let tmp = recog.base.match_wildcard(&mut recog.err_handler)?;
		        unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<WildContext<TF::Tok>>().unwrap()._wild48 = Some(tmp); } 
		        let temp = unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<WildContext<TF::Tok>>().unwrap()._wild48.clone().unwrap() };
		        unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<WildContext<TF::Tok>>().unwrap().picks.push(temp, recog.get_arena()); } 
		        assert_eq!(recog.ctx().unwrap().as_rule_context::<WildContext<TF::Tok>>().unwrap().picks.len(), 2);
		        }}
			_ => Err(ANTLRError::no_alt(&mut recog.base))?
		}
		})
	}
}
//------------------- sum ----------------
pub type SumContextAll<'input, 'arena, Tok = CommonToken<'input>> = SumContext<'input, 'arena, Tok>;

pub type SumContext<'input, 'arena, Tok = CommonToken<'input>> = BaseParserRuleContext<'input, 'arena, SumContextExt<'input, 'arena, Tok>, ListLabelsParserNodeKind, Tok>;
#[derive(Debug)]
pub struct SumContextExt<'input: 'arena, 'arena, Tok: Token + 'input = CommonToken<'input>> {
	pub operands: ArenaList<'arena, &'arena SumContextAll<'input, 'arena, Tok>>,
	pub op: Option<&'arena Tok>,
	pub sum: Option<&'arena SumContextAll<'input, 'arena, Tok>>,
    ph: PhantomData<(&'arena (), &'input Tok)>,
}

dbt_antlr_runtime::impl_ctx! { @plain ListLabelsParserNodeKind::SumContext, SumContextExt, RULE_sum }

impl<'input: 'arena, 'arena, Tok: Token + 'input> SumContextExt<'input, 'arena, Tok>{
	fn create(arena: &'arena Arena, parent: Option<&'arena ListLabelsParserNode<'input, 'arena, Tok>>, invoking_state: i32) -> Result<&'arena mut ListLabelsParserNode<'input, 'arena, Tok>, ANTLRError>
    {
        BaseParserRuleContext::create(arena, parent, invoking_state, SumContextExt {
				op: None, 
				sum: None, 
				operands: ArenaList::new(), 
				ph: PhantomData
			}
		)
	}
}
pub trait SumContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    fn power(&self) -> Option<&'arena PowerContextAll<'input, 'arena, Tok>>;
    fn sum_all(&self) -> Vec<&'arena SumContextAll<'input, 'arena, Tok>>;
    fn sum(&self, i: usize) -> Option<&'arena SumContextAll<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> SumContextAttrs<'input, 'arena, Tok> for SumContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    fn power(&self) -> Option<&'arena PowerContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    fn sum_all(&self) -> Vec<&'arena SumContextAll<'input, 'arena, Tok>> {
        self.children_of_type().collect()
    }
    fn sum(&self, i: usize) -> Option<&'arena SumContextAll<'input, 'arena, Tok>> {
        self.child_of_type(i)
    }
}

impl<'input, 'arena, Input, TF> ListLabelsParser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn  sum(&mut self,) -> Result<&'arena SumContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self.sum_rec(0)
	}

	fn sum_rec(&mut self, _p: i32) -> Result<&'arena SumContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::check_thread_stack!(self.sum_rec(_p));
        dbt_antlr_runtime::parse_rule!(rec recog = self, _parentctx, _parentState, SumContext<TF::Tok>, RULE_sum, 4, |_parentctx| SumContextExt::create(recog.get_arena(), _parentctx, recog.get_state()); _p; {
        let _local_ctx_fn = |recog: &Self| -> &'arena SumContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let _startState = 4;
        let mut _alt: i32;
		/*------- Outer Most Alt 1 -------*/
		{
		{
		recog.base.set_state(53);
		recog.power_rec(0)?;
		}
		let tmp = recog.input.lt(-1);
		recog.base.with_mut_ctx(|ctx| { ctx.set_stop(tmp.map(|t| t as _)); });
		recog.base.set_state(65);
		recog.err_handler.sync(&mut recog.base)?;
		_alt = recog.get_interpreter().adaptive_predict(6,&mut recog.base)?;
		while { _alt!=2 && _alt!=INVALID_ALT } {
			if _alt==1 {
				recog.trigger_exit_rule_event()?;
				{
				recog.base.set_state(63);
				recog.err_handler.sync(&mut recog.base)?;
				match recog.get_interpreter().adaptive_predict(5,&mut recog.base)? {
					1 =>{
						{
						/*recRuleAltStartAction*/
						let tmp = SumContextExt::create(recog.get_arena(), _parentctx, _parentState)?;
						let _prevctx = recog.push_new_recursion_context(tmp.into(), _startState, RULE_sum)?;
						let arena = recog.get_arena();
						recog.base.with_mut_ctx(|ctx| {
						ctx.as_rule_context_mut::<SumContext<TF::Tok>>().unwrap().operands.push(_prevctx.as_rule_context().unwrap(), arena);
						});

						recog.base.set_state(55);
						if !({recog.precpred(None, 3)}) {
							Err(ANTLRError::failed_predicate(&mut recog.base, Some("recog.precpred(None, 3)".to_owned()), None))?;
						}
						recog.base.set_state(56);
						let tmp = recog.base.match_token(ListLabels_T__7,&mut recog.err_handler)?;
						unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<SumContext<TF::Tok>>().unwrap().op = Some(tmp); } 
						recog.base.set_state(57);
						let tmp = recog.sum_rec(4)?;
						unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<SumContext<TF::Tok>>().unwrap().sum = Some(tmp); } 
						let temp = unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<SumContext<TF::Tok>>().unwrap().sum.clone().unwrap() };
						unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<SumContext<TF::Tok>>().unwrap().operands.push(temp, recog.get_arena()); } 
						}
					}
				,
					2 =>{
						{
						/*recRuleAltStartAction*/
						let tmp = SumContextExt::create(recog.get_arena(), _parentctx, _parentState)?;
						let _prevctx = recog.push_new_recursion_context(tmp.into(), _startState, RULE_sum)?;
						let arena = recog.get_arena();
						recog.base.with_mut_ctx(|ctx| {
						ctx.as_rule_context_mut::<SumContext<TF::Tok>>().unwrap().operands.push(_prevctx.as_rule_context().unwrap(), arena);
						});

						recog.base.set_state(58);
						if !({recog.precpred(None, 2)}) {
							Err(ANTLRError::failed_predicate(&mut recog.base, Some("recog.precpred(None, 2)".to_owned()), None))?;
						}
						recog.base.set_state(59);
						let tmp = recog.base.match_token(ListLabels_T__4,&mut recog.err_handler)?;
						unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<SumContext<TF::Tok>>().unwrap().op = Some(tmp); } 
						recog.base.set_state(60);
						let tmp = recog.sum_rec(3)?;
						unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<SumContext<TF::Tok>>().unwrap().sum = Some(tmp); } 
						let temp = unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<SumContext<TF::Tok>>().unwrap().sum.clone().unwrap() };
						unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<SumContext<TF::Tok>>().unwrap().operands.push(temp, recog.get_arena()); } 
						assert_eq!(recog.ctx().unwrap().as_rule_context::<SumContext<TF::Tok>>().unwrap().operands.len(), 2);
						}
					}

					_ => {}
				}
				} 
			}
			recog.base.set_state(67);
			recog.err_handler.sync(&mut recog.base)?;
			_alt = recog.get_interpreter().adaptive_predict(6,&mut recog.base)?;
		}
		}
		})
	}
}
//------------------- power ----------------
#[derive(Debug)]
#[repr(C, u16)]
pub enum PowerContextAll<'input, 'arena, Tok = CommonToken<'input>>
where
    'input: 'arena,
    Tok: Token + 'input,
{
	RaiseContext(RaiseContext<'input, 'arena, Tok>),
	LiteralContext(LiteralContext<'input, 'arena, Tok>),
    Error(PowerContext<'input, 'arena, Tok>)
}

dbt_antlr_runtime::impl_rule_context! { PowerContextAll { } { RaiseContext, LiteralContext, Error, } }
dbt_antlr_runtime::impl_parser_rule_context! { PowerContextAll { } { RaiseContext, LiteralContext, Error, } }
dbt_antlr_runtime::impl_node_inner! { ListLabelsParserNodeKind::PowerContext::PowerContextAll { RaiseContext, LiteralContext, Error, } }

impl<'input, 'arena, Tok> Deref for PowerContextAll<'input, 'arena, Tok>
where
    'input: 'arena,
    Tok: Token + 'input,
{
	type Target = dyn PowerContextAttrs<'input, 'arena, Tok> + 'arena;
	fn deref(&self) -> &Self::Target{
		use PowerContextAll::*;
		match self{
			RaiseContext(inner) => inner,
			LiteralContext(inner) => inner,
            Error(inner) => inner
		}
	}
}

pub type PowerContext<'input, 'arena, Tok = CommonToken<'input>> = BaseParserRuleContext<'input, 'arena, PowerContextExt<'input, 'arena, Tok>, ListLabelsParserNodeKind, Tok>;
#[derive(Debug)]
pub struct PowerContextExt<'input: 'arena, 'arena, Tok: Token + 'input = CommonToken<'input>> {
    ph: PhantomData<(&'arena (), &'input Tok)>,
}

dbt_antlr_runtime::impl_ctx! { @labeled ListLabelsParserNodeKind::PowerContext, PowerContextAll, PowerContextExt, RULE_power }
impl<'input: 'arena, 'arena, Tok: Token + 'input> PowerContextExt<'input, 'arena, Tok>{
	fn create(arena: &'arena Arena, parent: Option<&'arena ListLabelsParserNode<'input, 'arena, Tok>>, invoking_state: i32) -> Result<&'arena mut ListLabelsParserNode<'input, 'arena, Tok>, ANTLRError>
    {
        BaseParserRuleContext::create(arena, parent, invoking_state, PowerContextExt {
				ph: PhantomData
			}
		)
	}
}
pub trait PowerContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
}

impl<'input, 'arena, Tok: Token + 'input> PowerContextAttrs<'input, 'arena, Tok> for PowerContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
}

pub type RaiseContext<'input, 'arena, Tok = CommonToken<'input>> = BaseParserRuleContext<'input, 'arena, RaiseContextExt<'input, 'arena, Tok>, ListLabelsParserNodeKind, Tok>;

pub trait RaiseContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
	fn power_all(&self) -> Vec<&'arena PowerContextAll<'input, 'arena, Tok>>;
	fn power(&self, i: usize) -> Option<&'arena PowerContextAll<'input, 'arena, Tok>>;
}

impl<'input: 'arena, 'arena, Tok: Token + 'input> RaiseContextAttrs<'input, 'arena, Tok> for RaiseContext<'input, 'arena, Tok>
{
    fn power_all(&self) -> Vec<&'arena PowerContextAll<'input, 'arena, Tok>> {
        self.children_of_type().collect()
    }
    fn power(&self, i: usize) -> Option<&'arena PowerContextAll<'input, 'arena, Tok>> {
        self.child_of_type(i)
    }
}
#[derive(Debug)]
pub struct RaiseContextExt<'input: 'arena, 'arena, Tok: Token + 'input = CommonToken<'input>> {
	base: PowerContextExt<'input, 'arena, Tok>,
	pub bases: ArenaList<'arena, &'arena PowerContextAll<'input, 'arena, Tok>>,
	pub power: Option<&'arena PowerContextAll<'input, 'arena, Tok>>,
    pd: PhantomData<(&'arena (), &'input Tok)>
}

dbt_antlr_runtime::impl_ctx! { @alt ListLabelsParserNodeKind::PowerContext, PowerContextAll::RaiseContext, RaiseContextExt, RULE_power }

impl<'input, 'arena, Tok> PowerContextAttrs<'input, 'arena, Tok> for RaiseContext<'input, 'arena, Tok>
where
    'input: 'arena,
    Tok: Token + 'input,
{
}

impl<'input: 'arena, 'arena, Tok: Token + 'input> RaiseContextExt<'input, 'arena, Tok> {
	fn new(base: PowerContextExt<'input, 'arena, Tok>) -> Self {
        Self {
            base,
            power:None, 
            bases: ArenaList::new(), 
            pd: PhantomData
        }
    }

	fn copy_from(src: &mut ListLabelsParserNode<'input, 'arena, Tok>) {
        let invoking_state = src.get_invoking_state();
        let ctx = {
            let Some(base_ctx): Option<&mut PowerContext<'input, 'arena, Tok>> = src.as_rule_context_mut() else {
                panic!("invalid node type for copy_from!");
            };
            let tmp = unsafe { std::ptr::read(base_ctx) };
            PowerContextAll::RaiseContext(tmp.morph(|ext_src| Self::new(ext_src)))
        };
let _old = std::mem::replace(dbt_antlr_runtime::cast_unchecked!(src => mut PowerContextAll<'input, 'arena, Tok>), ctx);
        std::mem::forget(_old);
        src.set_invoking_state(invoking_state);
        src.node_tag = <Self as CustomRuleContext<'input, 'arena, Tok>>::node_tag();
	}
}

pub type LiteralContext<'input, 'arena, Tok = CommonToken<'input>> = BaseParserRuleContext<'input, 'arena, LiteralContextExt<'input, 'arena, Tok>, ListLabelsParserNodeKind, Tok>;

pub trait LiteralContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
	/// Retrieves first TerminalNode corresponding to token INT
	/// Returns `None` if there is no child corresponding to token INT
	fn INT(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
}

impl<'input: 'arena, 'arena, Tok: Token + 'input> LiteralContextAttrs<'input, 'arena, Tok> for LiteralContext<'input, 'arena, Tok>
{
    /// Retrieves first TerminalNode corresponding to token INT
    /// Returns `None` if there is no child corresponding to token INT
    fn INT(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ListLabels_INT, 0)
    }
}
#[derive(Debug)]
pub struct LiteralContextExt<'input: 'arena, 'arena, Tok: Token + 'input = CommonToken<'input>> {
	base: PowerContextExt<'input, 'arena, Tok>,
    pd: PhantomData<(&'arena (), &'input Tok)>
}

dbt_antlr_runtime::impl_ctx! { @alt ListLabelsParserNodeKind::PowerContext, PowerContextAll::LiteralContext, LiteralContextExt, RULE_power }

impl<'input, 'arena, Tok> PowerContextAttrs<'input, 'arena, Tok> for LiteralContext<'input, 'arena, Tok>
where
    'input: 'arena,
    Tok: Token + 'input,
{
}

impl<'input: 'arena, 'arena, Tok: Token + 'input> LiteralContextExt<'input, 'arena, Tok> {
	fn new(base: PowerContextExt<'input, 'arena, Tok>) -> Self {
        Self {
            base,
            pd: PhantomData
        }
    }

	fn copy_from(src: &mut ListLabelsParserNode<'input, 'arena, Tok>) {
        let invoking_state = src.get_invoking_state();
        let ctx = {
            let Some(base_ctx): Option<&mut PowerContext<'input, 'arena, Tok>> = src.as_rule_context_mut() else {
                panic!("invalid node type for copy_from!");
            };
            let tmp = unsafe { std::ptr::read(base_ctx) };
            PowerContextAll::LiteralContext(tmp.morph(|ext_src| Self::new(ext_src)))
        };
let _old = std::mem::replace(dbt_antlr_runtime::cast_unchecked!(src => mut PowerContextAll<'input, 'arena, Tok>), ctx);
        std::mem::forget(_old);
        src.set_invoking_state(invoking_state);
        src.node_tag = <Self as CustomRuleContext<'input, 'arena, Tok>>::node_tag();
	}
}

impl<'input, 'arena, Input, TF> ListLabelsParser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn  power(&mut self,) -> Result<&'arena PowerContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self.power_rec(0)
	}

	fn power_rec(&mut self, _p: i32) -> Result<&'arena PowerContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::check_thread_stack!(self.power_rec(_p));
        dbt_antlr_runtime::parse_rule!(rec recog = self, _parentctx, _parentState, PowerContext<TF::Tok>, RULE_power, 6, |_parentctx| PowerContextExt::create(recog.get_arena(), _parentctx, recog.get_state()); _p; {
        let _local_ctx_fn = |recog: &Self| -> &'arena PowerContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let _startState = 6;
        let mut _alt: i32;
		/*------- Outer Most Alt 1 -------*/
		{
		{
		recog.base.with_mut_ctx(|ctx| { LiteralContextExt::copy_from(ctx); });
		let _local_ctx_fn = |recog: &Self| -> &'arena LiteralContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};

		recog.base.set_state(69);
		recog.base.match_token(ListLabels_INT,&mut recog.err_handler)?;
		}
		let tmp = recog.input.lt(-1);
		recog.base.with_mut_ctx(|ctx| { ctx.set_stop(tmp.map(|t| t as _)); });
		recog.base.set_state(76);
		recog.err_handler.sync(&mut recog.base)?;
		_alt = recog.get_interpreter().adaptive_predict(7,&mut recog.base)?;
		while { _alt!=2 && _alt!=INVALID_ALT } {
			if _alt==1 {
				recog.trigger_exit_rule_event()?;
				{
				{
				/*recRuleLabeledAltStartAction*/
				let tmp = PowerContextExt::create(recog.get_arena(), _parentctx, _parentState)?;
				RaiseContextExt::copy_from(tmp);
				let _prevctx = recog.push_new_recursion_context(tmp, _startState, RULE_power)?;
				let _local_ctx_fn = |recog: &Self| -> &'arena RaiseContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
				let arena = recog.get_arena();
				recog.base.with_mut_ctx(|ctx| {
				ctx.as_rule_context_mut::<RaiseContext<TF::Tok>>().unwrap().bases.push(_prevctx.as_rule_context().unwrap(), arena);
				});

				recog.base.set_state(71);
				if !({recog.precpred(None, 2)}) {
					Err(ANTLRError::failed_predicate(&mut recog.base, Some("recog.precpred(None, 2)".to_owned()), None))?;
				}
				recog.base.set_state(72);
				recog.base.match_token(ListLabels_T__8,&mut recog.err_handler)?;
				recog.base.set_state(73);
				let tmp = recog.power_rec(3)?;
				unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<RaiseContext<TF::Tok>>().unwrap().power = Some(tmp); } 
				let temp = unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<RaiseContext<TF::Tok>>().unwrap().power.clone().unwrap() };
				unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<RaiseContext<TF::Tok>>().unwrap().bases.push(temp, recog.get_arena()); } 
				}
				} 
			}
			recog.base.set_state(78);
			recog.err_handler.sync(&mut recog.base)?;
			_alt = recog.get_interpreter().adaptive_predict(7,&mut recog.base)?;
		}
		}
		})
	}
}
//------------------- wilds ----------------
pub type WildsContextAll<'input, 'arena, Tok = CommonToken<'input>> = WildsContext<'input, 'arena, Tok>;

pub type WildsContext<'input, 'arena, Tok = CommonToken<'input>> = BaseParserRuleContext<'input, 'arena, WildsContextExt<'input, 'arena, Tok>, ListLabelsParserNodeKind, Tok>;
#[derive(Debug)]
pub struct WildsContextExt<'input: 'arena, 'arena, Tok: Token + 'input = CommonToken<'input>> {
	pub one: Option<&'arena Tok>,
	pub _wild84: Option<&'arena Tok>,
	pub many: ArenaList<'arena, &'arena Tok>,
    ph: PhantomData<(&'arena (), &'input Tok)>,
}

dbt_antlr_runtime::impl_ctx! { @plain ListLabelsParserNodeKind::WildsContext, WildsContextExt, RULE_wilds }

impl<'input: 'arena, 'arena, Tok: Token + 'input> WildsContextExt<'input, 'arena, Tok>{
	fn create(arena: &'arena Arena, parent: Option<&'arena ListLabelsParserNode<'input, 'arena, Tok>>, invoking_state: i32) -> Result<&'arena mut ListLabelsParserNode<'input, 'arena, Tok>, ANTLRError>
    {
        BaseParserRuleContext::create(arena, parent, invoking_state, WildsContextExt {
				one: None, _wild84: None, 
				many: ArenaList::new(), 
				ph: PhantomData
			}
		)
	}
}
pub trait WildsContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    /// Retrieves first TerminalNode corresponding to token EOF
    /// Returns `None` if there is no child corresponding to token EOF
    fn EOF(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> WildsContextAttrs<'input, 'arena, Tok> for WildsContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    /// Retrieves first TerminalNode corresponding to token EOF
    /// Returns `None` if there is no child corresponding to token EOF
    fn EOF(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ListLabels_EOF, 0)
    }
}

impl<'input, 'arena, Input, TF> ListLabelsParser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
	pub fn wilds(&mut self,) -> Result<&'arena WildsContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, WildsContext<TF::Tok>, RULE_wilds, 8, |_parentctx| WildsContextExt::create(recog.get_arena(), _parentctx, recog.get_state()); {
        let _local_ctx_fn = |recog: &Self| -> &'arena WildsContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		recog.base.set_state(90);
		recog.err_handler.sync(&mut recog.base)?;
		match recog.get_interpreter().adaptive_predict(10,&mut recog.base)? {
			1 =>{
				/*------- Outer Most Alt 1 -------*/
				{
				recog.base.set_state(80);
				recog.err_handler.sync(&mut recog.base)?;
				_la = recog.base.input.la(1);
				if (((_la) & !0x3f) == 0 && ((1u64 << _la) & 16382) != 0) {
					{
					recog.base.set_state(79);
					let tmp = recog.base.match_wildcard(&mut recog.err_handler)?;
					unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<WildsContext<TF::Tok>>().unwrap().one = Some(tmp); } 
					}
				}

				recog.base.set_state(82);
				recog.base.match_token(ListLabels_EOF,&mut recog.err_handler)?;
				}
			}
		,
			2 =>{
				/*------- Outer Most Alt 2 -------*/
				{
				recog.base.set_state(83);
				recog.base.match_token(ListLabels_T__9,&mut recog.err_handler)?;
				recog.base.set_state(85); 
				recog.err_handler.sync(&mut recog.base)?;
				_la = recog.base.input.la(1);
				loop {
					{
					{
					recog.base.set_state(84);
					let tmp = recog.base.match_wildcard(&mut recog.err_handler)?;
					unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<WildsContext<TF::Tok>>().unwrap()._wild84 = Some(tmp); } 
					let temp = unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<WildsContext<TF::Tok>>().unwrap()._wild84.clone().unwrap() };
					unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<WildsContext<TF::Tok>>().unwrap().many.push(temp, recog.get_arena()); } 
					}
					}
					recog.base.set_state(87); 
					recog.err_handler.sync(&mut recog.base)?;
					_la = recog.base.input.la(1);
					if !((((_la) & !0x3f) == 0 && ((1u64 << _la) & 16382) != 0)) {break}
				}
				recog.base.set_state(89);
				recog.base.match_token(ListLabels_EOF,&mut recog.err_handler)?;
				}
			}

			_ => {}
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
static _serializedATN: [u32; 1207] = [
    1346458702, 3, 16909060, 29, 13, 93, 99, 1, 1, 11, 5, 29, 651, 680, 
    495, 1175, 5, 1180, 2, 1186, 11, 1197, 5, 1202, 5, 1207, 2, 1182, 4, 
    2, 0, 8, 0, 1, 4294967295, 4294967295, 7, 0, 16, 1, 0, 4294967295, 4294967295, 
    2, 1, 8, 1, 1, 4294967295, 4294967295, 7, 1, 16, 2, 0, 4294967295, 4294967295, 
    2, 2, 12, 2, 1, 4294967295, 4294967295, 7, 2, 16, 3, 0, 4294967295, 
    4294967295, 2, 3, 12, 3, 1, 4294967295, 4294967295, 7, 3, 16, 4, 0, 
    4294967295, 4294967295, 2, 4, 8, 4, 1, 4294967295, 4294967295, 7, 4, 
    16, 5, 0, 4294967295, 4294967295, 1, 0, 8, 5, 1, 4294967295, 4294967295, 
    1, 0, 32, 6, 1, 4294967295, 4294967295, 1, 0, 8, 7, 1, 4294967295, 4294967295, 
    5, 0, 8, 8, 1, 14, 4294967295, 8, 0, 8, 9, 1, 4294967295, 4294967295, 
    10, 0, 8, 10, 2, 4294967295, 4294967295, 12, 0, 8, 12, 1, 4294967295, 
    17, 9, 0, 8, 13, 1, 4294967295, 4294967295, 1, 0, 32, 14, 1, 4294967295, 
    4294967295, 1, 0, 32, 15, 1, 4294967295, 4294967295, 5, 0, 8, 16, 1, 
    21, 4294967295, 8, 0, 8, 17, 1, 4294967295, 4294967295, 10, 0, 8, 18, 
    2, 4294967295, 4294967295, 12, 0, 8, 20, 1, 4294967295, 24, 9, 0, 8, 
    21, 1, 4294967295, 4294967295, 1, 0, 72, 22, 1, 4294967295, 4294967295, 
    1, 0, 32, 23, 1, 4294967295, 4294967295, 1, 0, 8, 24, 1, 4294967295, 
    4294967295, 1, 1, 32, 25, 1, 4294967295, 4294967295, 1, 1, 32, 26, 1, 
    4294967295, 4294967295, 1, 1, 8, 27, 1, 4294967295, 4294967295, 1, 1, 
    32, 28, 1, 4294967295, 4294967295, 1, 1, 8, 29, 1, 4294967295, 4294967295, 
    5, 1, 8, 30, 1, 34, 4294967295, 8, 1, 8, 31, 1, 4294967295, 4294967295, 
    10, 1, 8, 32, 2, 4294967295, 4294967295, 12, 1, 8, 34, 1, 4294967295, 
    37, 9, 1, 8, 35, 1, 4294967295, 4294967295, 1, 1, 32, 36, 1, 4294967295, 
    4294967295, 4, 1, 8, 37, 1, 40, 4294967295, 8, 1, 8, 38, 1, 4294967295, 
    4294967295, 11, 1, 8, 39, 2, 4294967295, 4294967295, 12, 1, 8, 41, 1, 
    4294967295, 41, 1, 1, 8, 42, 1, 4294967295, 4294967295, 1, 1, 32, 43, 
    1, 4294967295, 4294967295, 1, 1, 32, 44, 1, 4294967295, 4294967295, 
    1, 1, 72, 45, 1, 4294967295, 4294967295, 1, 1, 32, 46, 1, 4294967295, 
    4294967295, 1, 1, 32, 47, 1, 4294967295, 4294967295, 1, 1, 72, 48, 1, 
    4294967295, 4294967295, 3, 1, 8, 49, 3, 51, 4294967295, 8, 1, 8, 52, 
    1, 4294967295, 4294967295, 1, 2, 72, 53, 1, 4294967295, 4294967295, 
    1, 2, 8, 54, 1, 4294967295, 4294967295, 1, 2, 8, 55, 1, 4294967295, 
    4294967295, 1, 2, 72, 56, 1, 4294967295, 4294967295, 1, 2, 32, 57, 1, 
    4294967295, 4294967295, 1, 2, 8, 58, 1, 4294967295, 4294967295, 1, 2, 
    72, 59, 1, 4294967295, 4294967295, 1, 2, 32, 60, 1, 4294967295, 4294967295, 
    1, 2, 8, 61, 1, 4294967295, 4294967295, 1, 2, 72, 62, 1, 4294967295, 
    4294967295, 1, 2, 8, 63, 1, 4294967295, 4294967295, 5, 2, 8, 64, 2, 
    64, 4294967295, 8, 2, 8, 66, 1, 4294967295, 4294967295, 10, 2, 10, 67, 
    2, 4294967295, 4294967295, 12, 2, 8, 69, 1, 4294967295, 67, 9, 2, 8, 
    70, 1, 4294967295, 4294967295, 1, 3, 72, 71, 1, 4294967295, 4294967295, 
    1, 3, 32, 72, 1, 4294967295, 4294967295, 1, 3, 8, 73, 1, 4294967295, 
    4294967295, 1, 3, 72, 74, 1, 4294967295, 4294967295, 1, 3, 32, 75, 1, 
    4294967295, 4294967295, 1, 3, 8, 76, 1, 4294967295, 4294967295, 5, 3, 
    8, 77, 1, 75, 4294967295, 8, 3, 8, 78, 1, 4294967295, 4294967295, 10, 
    3, 10, 79, 2, 4294967295, 4294967295, 12, 3, 8, 81, 1, 4294967295, 78, 
    9, 3, 8, 82, 1, 4294967295, 4294967295, 1, 4, 32, 83, 1, 4294967295, 
    4294967295, 3, 4, 8, 84, 2, 81, 4294967295, 8, 4, 8, 86, 1, 4294967295, 
    4294967295, 1, 4, 32, 87, 1, 4294967295, 4294967295, 1, 4, 32, 88, 1, 
    4294967295, 4294967295, 1, 4, 32, 89, 1, 4294967295, 4294967295, 4, 
    4, 8, 90, 1, 86, 4294967295, 8, 4, 8, 91, 1, 4294967295, 4294967295, 
    11, 4, 8, 92, 2, 4294967295, 4294967295, 12, 4, 8, 94, 1, 4294967295, 
    87, 1, 4, 32, 95, 1, 4294967295, 4294967295, 3, 4, 8, 96, 2, 91, 4294967295, 
    8, 4, 8, 98, 1, 4294967295, 4294967295, 1, 4, 0, 99, 0, 4294967295, 
    4294967295, 1, 10, 0, 0, 0, 1, 50, 0, 0, 0, 1, 52, 0, 0, 0, 1, 68, 0, 
    0, 0, 1, 90, 0, 0, 0, 3, 2, 1, 15, 0, 5, 12, 1, 0, 0, 3, 2, 1, 14, 0, 
    1, 11, 0, 0, 0, 1, 17, 0, 0, 0, 1, 13, 0, 0, 0, 1, 16, 0, 0, 0, 1, 18, 
    0, 0, 0, 1, 15, 0, 0, 0, 5, 22, 2, 0, 0, 5, 21, 11, 0, 0, 1, 19, 0, 
    0, 0, 1, 24, 0, 0, 0, 1, 20, 0, 0, 0, 1, 23, 0, 0, 0, 1, 25, 0, 0, 0, 
    1, 22, 0, 0, 0, 4, 26, 0, 0, 1, 5, 27, 4294967295, 0, 0, 1, 1, 0, 0, 
    0, 5, 29, 11, 0, 0, 5, 30, 3, 0, 0, 3, 4, 2, 35, 0, 5, 32, 4, 0, 0, 
    3, 4, 2, 34, 0, 1, 31, 0, 0, 0, 1, 37, 0, 0, 0, 1, 33, 0, 0, 0, 1, 36, 
    0, 0, 0, 1, 51, 0, 0, 0, 1, 35, 0, 0, 0, 7, 40, 0, 0, 0, 1, 38, 0, 0, 
    0, 1, 41, 0, 0, 0, 1, 39, 0, 0, 0, 1, 42, 0, 0, 0, 1, 43, 0, 0, 0, 3, 
    6, 3, 51, 0, 5, 45, 7, 0, 0, 9, 46, 0, 0, 0, 6, 47, 1, 4294967295, 0, 
    9, 48, 0, 0, 0, 9, 49, 0, 0, 0, 6, 51, 1, 4294967295, 0, 1, 28, 0, 0, 
    0, 1, 39, 0, 0, 0, 1, 44, 0, 0, 0, 1, 3, 0, 0, 0, 6, 53, 2, 4294967295, 
    0, 3, 6, 3, 54, 0, 1, 65, 0, 0, 0, 10, 56, 3, 0, 0, 5, 57, 8, 0, 0, 
    3, 4, 2, 64, 4, 10, 59, 2, 0, 0, 5, 60, 5, 0, 0, 3, 4, 2, 61, 3, 6, 
    62, 2, 4294967295, 0, 1, 64, 0, 0, 0, 1, 55, 0, 0, 0, 1, 58, 0, 0, 0, 
    1, 67, 0, 0, 0, 1, 63, 0, 0, 0, 1, 66, 0, 0, 0, 1, 5, 0, 0, 0, 1, 65, 
    0, 0, 0, 6, 69, 3, 4294967295, 0, 5, 70, 12, 0, 0, 1, 76, 0, 0, 0, 10, 
    72, 2, 0, 0, 5, 73, 9, 0, 0, 3, 6, 3, 75, 3, 1, 71, 0, 0, 0, 1, 78, 
    0, 0, 0, 1, 74, 0, 0, 0, 1, 77, 0, 0, 0, 1, 7, 0, 0, 0, 1, 76, 0, 0, 
    0, 9, 81, 0, 0, 0, 1, 79, 0, 0, 0, 1, 81, 0, 0, 0, 1, 82, 0, 0, 0, 5, 
    91, 4294967295, 0, 0, 5, 85, 10, 0, 0, 9, 86, 0, 0, 0, 1, 84, 0, 0, 
    0, 1, 87, 0, 0, 0, 1, 85, 0, 0, 0, 1, 88, 0, 0, 0, 1, 89, 0, 0, 0, 5, 
    91, 4294967295, 0, 0, 1, 80, 0, 0, 0, 1, 83, 0, 0, 0, 1, 9, 0, 0, 0, 
    0, 1, 1, 0, 2, 5, 6, 96, 0, 0, 0, 15, 22, 35, 41, 50, 63, 65, 76, 80, 
    87, 90, 0, 2, 4, 6, 8, 1, 3, 5, 7, 9
];