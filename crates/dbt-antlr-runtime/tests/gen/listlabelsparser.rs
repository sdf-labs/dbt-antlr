// Generated from ListLabels.g4 by dbt-antlr 0.17
use dbt_antlr_runtime::prelude::*;
use dbt_antlr_runtime::atn::ParserATNSimulatorManager as ATNSimulatorManager;
dbt_antlr_runtime::check_version!("0","17");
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
    #[inline]
	pub fn file(&mut self,) -> Result<&'arena FileContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._file(-1)
	}

	fn _file(&mut self, _invoking_state: i32) -> Result<&'arena FileContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::check_thread_stack!(self._file(_invoking_state));
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| FileContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena FileContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
        let mut _alt: i32;
		/*------- Outer Most Alt 1 -------*/
		{
		let tmp = recog._item(10)?;
		unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<FileContext<TF::Tok>>().unwrap().item = Some(tmp); } 
		let temp = unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<FileContext<TF::Tok>>().unwrap().item.clone().unwrap() };
		unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<FileContext<TF::Tok>>().unwrap().items.push(temp, recog.get_arena()); } 
		_la = recog.base.input.la(1);
		while !(_la==ListLabels_T__0) && !(_la==ListLabels_T__1) && recog.err_handler.sync(&mut recog.base, 15)? {
			_la = recog.base.input.la(1);
		}
		while _la==ListLabels_T__0 {
			{
			{
			recog.base.match_token(ListLabels_T__0, 11, &mut recog.err_handler)?;
			let tmp = recog._item(12)?;
			unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<FileContext<TF::Tok>>().unwrap().item = Some(tmp); } 
			let temp = unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<FileContext<TF::Tok>>().unwrap().item.clone().unwrap() };
			unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<FileContext<TF::Tok>>().unwrap().items.push(temp, recog.get_arena()); } 
			}
			}
			_la = recog.base.input.la(1);
			while !(_la==ListLabels_T__0) && !(_la==ListLabels_T__1) && recog.err_handler.sync(&mut recog.base, 17)? {
				_la = recog.base.input.la(1);
			}
		}
		recog.base.match_token(ListLabels_T__1, 18, &mut recog.err_handler)?;
		_alt = recog.base.adaptive_predict_sync(1, 22, &mut recog.err_handler)?;
		while { _alt!=2 && _alt!=INVALID_ALT } {
			if _alt==1 {
				{
				{
				let tmp = recog.base.match_token(ListLabels_ID, 19, &mut recog.err_handler)?;
				unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<FileContext<TF::Tok>>().unwrap().ID = Some(tmp); } 
				let temp = unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<FileContext<TF::Tok>>().unwrap().ID.clone().unwrap() };
				unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<FileContext<TF::Tok>>().unwrap().tags.push(temp, recog.get_arena()); } 
				}
				} 
			}
			_alt = recog.base.adaptive_predict_sync(1, 24, &mut recog.err_handler)?;
		}
		if !({recog.ctx().unwrap().as_rule_context::<FileContext<TF::Tok>>().unwrap().tags.len() < 1000}) {
			Err(ANTLRError::failed_predicate(&mut recog.base, 25, Some("$tags.len() < 1000".to_owned()), None))?;
		}
		recog.base.match_token(ListLabels_EOF, 26, &mut recog.err_handler)?;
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
    #[inline]
	pub fn item(&mut self,) -> Result<&'arena ItemContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._item(-1)
	}

	fn _item(&mut self, _invoking_state: i32) -> Result<&'arena ItemContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::check_thread_stack!(self._item(_invoking_state));
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| ItemContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena ItemContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		loop {
		match recog.base.input.la(1) {
		    ListLabels_ID  => {
		        /*------- Outer Most Alt 1 -------*/
		        recog.base.with_mut_ctx(|ctx| {
		            PairContextExt::copy_from(ctx);
		        });
		        let _local_ctx_fn = |recog: &Self| -> &'arena PairContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		        {
		        let tmp = recog.base.match_token(ListLabels_ID, 28, &mut recog.err_handler)?;
		        unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<PairContext<TF::Tok>>().unwrap().key = Some(tmp); } 
		        recog.base.match_token(ListLabels_T__2, 29, &mut recog.err_handler)?;
		        let tmp = recog.sum_rec(0, 30)?;
		        unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<PairContext<TF::Tok>>().unwrap().sum = Some(tmp); } 
		        let temp = unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<PairContext<TF::Tok>>().unwrap().sum.clone().unwrap() };
		        unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<PairContext<TF::Tok>>().unwrap().values.push(temp, recog.get_arena()); } 
		        _la = recog.base.input.la(1);
		        while _la==ListLabels_T__3 {
		        	{
		        	{
		        	recog.base.match_token(ListLabels_T__3, 31, &mut recog.err_handler)?;
		        	let tmp = recog.sum_rec(0, 32)?;
		        	unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<PairContext<TF::Tok>>().unwrap().sum = Some(tmp); } 
		        	let temp = unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<PairContext<TF::Tok>>().unwrap().sum.clone().unwrap() };
		        	unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<PairContext<TF::Tok>>().unwrap().values.push(temp, recog.get_arena()); } 
		        	}
		        	}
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
		        _la = recog.base.input.la(1);
		        while !(_la==ListLabels_T__4 || _la==ListLabels_T__5) && recog.err_handler.sync(&mut recog.base, 39)? {
		        	_la = recog.base.input.la(1);
		        }
		        loop {
		        	{
		        	{
		        	unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<SignedContext<TF::Tok>>().unwrap()._tset79 = recog.base.input.lt(1); }
		        	_la = recog.base.input.la(1);
		        	if { !(_la==ListLabels_T__4 || _la==ListLabels_T__5) } {
		        		let tmp = recog.err_handler.recover_inline(&mut recog.base, 38)?;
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
		        	_la = recog.base.input.la(1);
		        	while !(_la==ListLabels_T__4 || _la==ListLabels_T__5) && !(_la==ListLabels_INT) && recog.err_handler.sync(&mut recog.base, 41)? {
		        		_la = recog.base.input.la(1);
		        	}
		        	if !(_la==ListLabels_T__4 || _la==ListLabels_T__5) {break}
		        }
		        recog.power_rec(0, 43)?;
		        }}
		    ListLabels_T__6  => {
		        /*------- Outer Most Alt 3 -------*/
		        recog.base.with_mut_ctx(|ctx| {
		            WildContextExt::copy_from(ctx);
		        });
		        let _local_ctx_fn = |recog: &Self| -> &'arena WildContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		        {
		        recog.base.match_token(ListLabels_T__6, 44, &mut recog.err_handler)?;
		        let tmp = recog.base.match_wildcard(45, &mut recog.err_handler)?;
		        unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<WildContext<TF::Tok>>().unwrap().any = Some(tmp); } 
		        assert_ne!(if let Some(it) = &recog.ctx().unwrap().as_rule_context::<WildContext<TF::Tok>>().unwrap().any { it.get_text() } else { "null" } , "null");
		        let tmp = recog.base.match_wildcard(47, &mut recog.err_handler)?;
		        unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<WildContext<TF::Tok>>().unwrap()._wild47 = Some(tmp); } 
		        let temp = unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<WildContext<TF::Tok>>().unwrap()._wild47.clone().unwrap() };
		        unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<WildContext<TF::Tok>>().unwrap().picks.push(temp, recog.get_arena()); } 
		        let tmp = recog.base.match_wildcard(48, &mut recog.err_handler)?;
		        unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<WildContext<TF::Tok>>().unwrap()._wild48 = Some(tmp); } 
		        let temp = unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<WildContext<TF::Tok>>().unwrap()._wild48.clone().unwrap() };
		        unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<WildContext<TF::Tok>>().unwrap().picks.push(temp, recog.get_arena()); } 
		        assert_eq!(recog.ctx().unwrap().as_rule_context::<WildContext<TF::Tok>>().unwrap().picks.len(), 2);
		        }}
			_ => {
				recog.base.sync_or_no_alt(50, &mut recog.err_handler)?;
				continue
			}
		}
		break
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
		self.sum_rec(0, -1)
	}

	fn sum_rec(&mut self, _p: i32, _parentState: i32) -> Result<&'arena SumContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::check_thread_stack!(self.sum_rec(_p, _parentState));
        dbt_antlr_runtime::parse_rule!(rec recog = self, _parentctx, |_parentctx| SumContextExt::create(recog.get_arena(), _parentctx, _parentState); _p; {
        let _local_ctx_fn = |recog: &Self| -> &'arena SumContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let _startState = 4;
        let mut _alt: i32;
		/*------- Outer Most Alt 1 -------*/
		{
		{
		recog.power_rec(0, 53)?;
		}
		let tmp = recog.input.lt(-1);
		recog.base.with_mut_ctx(|ctx| { ctx.set_stop(tmp.map(|t| t as _)); });
		_alt = recog.get_interpreter().adaptive_predict(6, 65, &mut recog.base)?;
		while { _alt!=2 && _alt!=INVALID_ALT } {
			if _alt==1 {
				recog.trigger_exit_rule_event()?;
				{
				match recog.base.adaptive_predict_sync(5, 63, &mut recog.err_handler)? {
					1 =>{
						{
						/*recRuleAltStartAction*/
						let tmp = SumContextExt::create(recog.get_arena(), _parentctx, _parentState)?;
						let _prevctx = recog.push_new_recursion_context(tmp.into(), _startState)?;
						let arena = recog.get_arena();
						recog.base.with_mut_ctx(|ctx| {
						ctx.as_rule_context_mut::<SumContext<TF::Tok>>().unwrap().operands.push(_prevctx.as_rule_context().unwrap(), arena);
						});

						if !({recog.precpred(None, 3)}) {
							Err(ANTLRError::failed_predicate(&mut recog.base, 55, Some("recog.precpred(None, 3)".to_owned()), None))?;
						}
						let tmp = recog.base.match_token(ListLabels_T__7, 56, &mut recog.err_handler)?;
						unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<SumContext<TF::Tok>>().unwrap().op = Some(tmp); } 
						let tmp = recog.sum_rec(4, 57)?;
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
						let _prevctx = recog.push_new_recursion_context(tmp.into(), _startState)?;
						let arena = recog.get_arena();
						recog.base.with_mut_ctx(|ctx| {
						ctx.as_rule_context_mut::<SumContext<TF::Tok>>().unwrap().operands.push(_prevctx.as_rule_context().unwrap(), arena);
						});

						if !({recog.precpred(None, 2)}) {
							Err(ANTLRError::failed_predicate(&mut recog.base, 58, Some("recog.precpred(None, 2)".to_owned()), None))?;
						}
						let tmp = recog.base.match_token(ListLabels_T__4, 59, &mut recog.err_handler)?;
						unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<SumContext<TF::Tok>>().unwrap().op = Some(tmp); } 
						let tmp = recog.sum_rec(3, 60)?;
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
			_alt = recog.get_interpreter().adaptive_predict(6, 67, &mut recog.base)?;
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
		self.power_rec(0, -1)
	}

	fn power_rec(&mut self, _p: i32, _parentState: i32) -> Result<&'arena PowerContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::check_thread_stack!(self.power_rec(_p, _parentState));
        dbt_antlr_runtime::parse_rule!(rec recog = self, _parentctx, |_parentctx| PowerContextExt::create(recog.get_arena(), _parentctx, _parentState); _p; {
        let _local_ctx_fn = |recog: &Self| -> &'arena PowerContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let _startState = 6;
        let mut _alt: i32;
		/*------- Outer Most Alt 1 -------*/
		{
		{
		recog.base.with_mut_ctx(|ctx| { LiteralContextExt::copy_from(ctx); });
		let _local_ctx_fn = |recog: &Self| -> &'arena LiteralContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};

		recog.base.match_token(ListLabels_INT, 69, &mut recog.err_handler)?;
		}
		let tmp = recog.input.lt(-1);
		recog.base.with_mut_ctx(|ctx| { ctx.set_stop(tmp.map(|t| t as _)); });
		_alt = recog.get_interpreter().adaptive_predict(7, 76, &mut recog.base)?;
		while { _alt!=2 && _alt!=INVALID_ALT } {
			if _alt==1 {
				recog.trigger_exit_rule_event()?;
				{
				{
				/*recRuleLabeledAltStartAction*/
				let tmp = PowerContextExt::create(recog.get_arena(), _parentctx, _parentState)?;
				RaiseContextExt::copy_from(tmp);
				let _prevctx = recog.push_new_recursion_context(tmp, _startState)?;
				let _local_ctx_fn = |recog: &Self| -> &'arena RaiseContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
				let arena = recog.get_arena();
				recog.base.with_mut_ctx(|ctx| {
				ctx.as_rule_context_mut::<RaiseContext<TF::Tok>>().unwrap().bases.push(_prevctx.as_rule_context().unwrap(), arena);
				});

				if !({recog.precpred(None, 2)}) {
					Err(ANTLRError::failed_predicate(&mut recog.base, 71, Some("recog.precpred(None, 2)".to_owned()), None))?;
				}
				recog.base.match_token(ListLabels_T__8, 72, &mut recog.err_handler)?;
				let tmp = recog.power_rec(3, 73)?;
				unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<RaiseContext<TF::Tok>>().unwrap().power = Some(tmp); } 
				let temp = unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<RaiseContext<TF::Tok>>().unwrap().power.clone().unwrap() };
				unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<RaiseContext<TF::Tok>>().unwrap().bases.push(temp, recog.get_arena()); } 
				}
				} 
			}
			_alt = recog.get_interpreter().adaptive_predict(7, 78, &mut recog.base)?;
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
    #[inline]
	pub fn wilds(&mut self,) -> Result<&'arena WildsContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._wilds(-1)
	}

	fn _wilds(&mut self, _invoking_state: i32) -> Result<&'arena WildsContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| WildsContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena WildsContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		match recog.base.adaptive_predict_sync(10, 90, &mut recog.err_handler)? {
			1 =>{
				/*------- Outer Most Alt 1 -------*/
				{
				_la = recog.base.input.la(1);
				while !((((_la) & !0x3f) == 0 && ((1u64 << _la) & 16382) != 0)) && !(_la==ListLabels_EOF) && recog.err_handler.sync(&mut recog.base, 80)? {
					_la = recog.base.input.la(1);
				}
				if (((_la) & !0x3f) == 0 && ((1u64 << _la) & 16382) != 0) {
					{
					let tmp = recog.base.match_wildcard(79, &mut recog.err_handler)?;
					unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<WildsContext<TF::Tok>>().unwrap().one = Some(tmp); } 
					}
				}

				recog.base.match_token(ListLabels_EOF, 82, &mut recog.err_handler)?;
				}
			}
		,
			2 =>{
				/*------- Outer Most Alt 2 -------*/
				{
				recog.base.match_token(ListLabels_T__9, 83, &mut recog.err_handler)?;
				_la = recog.base.input.la(1);
				while !((((_la) & !0x3f) == 0 && ((1u64 << _la) & 16382) != 0)) && recog.err_handler.sync(&mut recog.base, 85)? {
					_la = recog.base.input.la(1);
				}
				loop {
					{
					{
					let tmp = recog.base.match_wildcard(84, &mut recog.err_handler)?;
					unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<WildsContext<TF::Tok>>().unwrap()._wild84 = Some(tmp); } 
					let temp = unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<WildsContext<TF::Tok>>().unwrap()._wild84.clone().unwrap() };
					unsafe { recog.ctx_mut().unwrap().as_rule_context_mut::<WildsContext<TF::Tok>>().unwrap().many.push(temp, recog.get_arena()); } 
					}
					}
					_la = recog.base.input.la(1);
					while !((((_la) & !0x3f) == 0 && ((1u64 << _la) & 16382) != 0)) && !(_la==ListLabels_EOF) && recog.err_handler.sync(&mut recog.base, 87)? {
						_la = recog.base.input.la(1);
					}
					if !((((_la) & !0x3f) == 0 && ((1u64 << _la) & 16382) != 0)) {break}
				}
				recog.base.match_token(ListLabels_EOF, 89, &mut recog.err_handler)?;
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
static _serializedATN: &[u8] = b"\
    ATN\x01\x01\x1a]\x05\x01\x0b\x01\n\x01\0\x04\x04\x04\x04\x02\x01\x14\
    \x07\"\x02\x01`\x072\x02\x01`\x072\x02\x01|\x07\"\x02\x01\xa4\x01\
    \x07!\x07\x03\x01\n\x01\x15\x02\x01\x03\x01\x04\x05\x02\x01\x03\x08\
    \x01\x06J\x02\x01\x03\x11\x0c\x02\x01\x04\t\x01\x03\x01\x05\x08\x04\
    \x01\x05\x04\x16\x05\x02\x01\x01\x08\x01\x06J\x02\x01\x03\x11\x0c\
    \x02\x01\x04\t\x01\x03\x014\0\0\x01\x15\x01\x01\x013!\x02\x15\x16\
    \x01\x15\x06\x01\x03\x02\n\x01\x15\x08\x01\x03\x02\x04\x05\x02\x01\
    \x03\x08\x01\x06J\x02\x01\x03\x11\x0c\x02\x01\x1e\t\x01\x03\x01\x07\
    \x04\0\x04\x02\x01\x01\x08\x11K\x02\x01\x03\x11\x0c\x01\x11\x01\x03\
    \x03\x10\x01\x15\x0e\x01\x19\x01\x16\x02\x01\x01\x19\x01\x19\x01\x06\
    \x04\x02\x01C\x02\x03\x01+\x01\x15\x01\x0b\x08\x01_!\x02\x16\x04\x01\
    \x01\x13\x03\x01\x01\x16\x01\x1a\x06\x01\x15\x10\x01#\x02\x0e\x08\
    \x01\x1a\x04\x01\x15\n\x013\x02\x06\x01\x16\x04\x01\x01\x01\x04E\x02\
    \x02\x01\x0f\x01\t\x08\x01\x06\xca\x02\x01\x03\x11\x0c\x02\x01y\t\
    \x01\x03!\x02\x16\x06\x01\x01\x15\x18\x01\x01\x0c\x01\x1a\x04\x01\
    \x15\x12\x01#\x03\x04\x06\x05\x02\x01\x05\x08\x01\x06\xca\x02\x01\
    \x03\x11\x0c\x02\x01\x8b\x01\t\x01\x03!\x02\t\x04C\x02\x02\x01\x01\
    \x11\x08\x11\x01\x05\x12\x01\x01\x05\x04\x14\x01\t\x04\x04\x02\x01\
    \x01\x08\x11K\x02\x01\x03\x11\x0c\x01\x11\x01\x05\x04\x01C\x02\x02\
    \x01\x13\x01\r\x08\x01\xa3\x01A\0\x1e\x0e\x1a\x0c\x12\x1a\x04\x16\
    \x08\x0e\x06";