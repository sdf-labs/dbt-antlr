// Generated from CSV.g4 by dbt-antlr 0.17
use dbt_antlr_runtime::prelude::*;
use dbt_antlr_runtime::atn::ParserATNSimulatorManager as ATNSimulatorManager;
use super::csvlistener::*;
use super::csvvisitor::*;

dbt_antlr_runtime::check_version!("0","17");
pub const CSV_T__0:i32=1; 
pub const CSV_T__1:i32=2; 
pub const CSV_T__2:i32=3; 
pub const CSV_WS:i32=4; 
pub const CSV_TEXT:i32=5; 
pub const CSV_STRING:i32=6;
pub const CSV_EOF:i32=EOF;
pub const RULE_csvFile:usize = 0; 
pub const RULE_hdr:usize = 1; 
pub const RULE_row:usize = 2; 
pub const RULE_field:usize = 3;
pub const ruleNames: [&'static str; 4] = [
    "csvFile", "hdr", "row", "field"
];

pub const _LITERAL_NAMES: [Option<&'static str>;4] = [
	None, Some("','"), Some("'\\r'"), Some("'\\n'")
];
pub const _SYMBOLIC_NAMES: [Option<&'static str>;7]  = [
	None, None, None, None, Some("WS"), Some("TEXT"), Some("STRING")
];

static VOCABULARY: LazyLock<Box<dyn Vocabulary>> = LazyLock::new(|| Box::new(VocabularyImpl::new(_LITERAL_NAMES.iter(), _SYMBOLIC_NAMES.iter(), None)));

pub type BaseParserType<'input, 'arena, Input, TF> = BaseParser<'input, 'arena, CSVParserExt<'input, 'arena>, CSVParserNodeKind, Input, TF>;
pub fn parser_simulator_manager() -> &'static ATNSimulatorManager { &ATN_SIMULATOR_MANAGER }

pub struct CSVParser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
	base: BaseParserType<'input, 'arena, Input, TF>,
    err_handler: ErrorStrategyDelegate<'input, 'arena, TF, BaseParserType<'input, 'arena, Input, TF>>,
}

impl<'input, 'arena, Input, TF> CSVParser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    fn with_delegate(arena: &'arena Arena, input: Input, err_handler: ErrorStrategyDelegate<'input, 'arena, TF, BaseParserType<'input, 'arena, Input, TF>>) -> Self {
		Self {
			base: BaseParser::new_base_parser(
				arena, input,
				CSVParserExt {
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
        L: CSVListener<'arena, TF::Tok> + 'static,
    {
        let id = ListenerId::new(&listener);
        self.base.add_dyn_parse_listener(listener);
        id
    }
}
pub trait Visitable<'input: 'arena, 'arena, Tok: Token + 'input> {
    fn accept<V>(&'arena self, visitor: &mut V) -> Result<V::Return, ANTLRError>
    where
        'input: 'arena,
        V: CSVVisitor<'input, 'arena, Tok> + ?Sized;
}
pub struct CSVTreeWalker;
impl CSVTreeWalker
{
    pub fn walk<'input, 'arena, Tok, L, T>(
        listener: Box<L>,
        tree: &'arena T,
    ) -> Result<Box<L>, ANTLRError>
    where
        'input: 'arena,
        L: CSVListener<'arena, Tok> + 'static,
        T: NodeInner<'input, 'arena, CSVParserNodeKind, Tok>,
        Tok: Token + 'input,
    {
        let listener_ptr = Box::into_raw(listener);
        let listener = unsafe { Box::from_raw(listener_ptr as *mut <CSVParserNodeKind as NodeKindType<Tok>>::Listener) };
        let listener = ParseTreeWalker::walk(listener, tree.as_node())?;
        Ok(unsafe { Box::from_raw(Box::into_raw(listener) as *mut L) } )
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u16)]
pub enum CSVParserNodeKind {
    Error = 0,
    Terminal = 1,
    CsvFileContext = 2,
    HdrContext = 3,
    RowContext = 4,
    FieldContext = 5,
}
pub type CSVParserNode<'input, 'arena, Tok = CommonToken<'input>> = TreeNode<'input, 'arena, CSVParserNodeKind, Tok>;

dbt_antlr_runtime::impl_deref! { parser => CSVParser }
dbt_antlr_runtime::impl_node_kind! { CSVParserNodeKind {
; CsvFileContext(enter_csvFile, exit_csvFile,  visit_csvFile), HdrContext(enter_hdr, exit_hdr,  visit_hdr), RowContext(enter_row, exit_row,  visit_row), FieldContext(enter_field, exit_field,  visit_field), 
    }; listener = dyn CSVListener<'arena, Tok>, visitor = CSVVisitor,
}

pub struct CSVParserExt<'input, 'arena> {
	_pd: PhantomData<(&'input str, &'arena ())>,
}

impl<'input, 'arena> CSVParserExt<'input, 'arena> {
}

dbt_antlr_runtime::impl_parser_recog! { CSVParserExt, CSVParserNodeKind, "CSV.g4" }

//------------------- csvFile ----------------
pub type CsvFileContextAll<'input, 'arena, Tok = CommonToken<'input>> = CsvFileContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_visitable! { CSVVisitor::CsvFileContext(visit_csvFile) }
dbt_antlr_runtime::impl_ctx! { CSVParserNodeKind, CsvFileContext, CsvFileContextExt, RULE_csvFile }

pub trait CsvFileContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    fn hdr(&self) -> Option<&'arena HdrContextAll<'input, 'arena, Tok>>;
    fn row_all(&self) -> Vec<&'arena RowContextAll<'input, 'arena, Tok>>;
    fn row(&self, i: usize) -> Option<&'arena RowContextAll<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> CsvFileContextAttrs<'input, 'arena, Tok> for CsvFileContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    fn hdr(&self) -> Option<&'arena HdrContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    fn row_all(&self) -> Vec<&'arena RowContextAll<'input, 'arena, Tok>> {
        self.children_of_type().collect()
    }
    fn row(&self, i: usize) -> Option<&'arena RowContextAll<'input, 'arena, Tok>> {
        self.child_of_type(i)
    }
}

impl<'input, 'arena, Input, TF> CSVParser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn csvFile(&mut self,) -> Result<&'arena CsvFileContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._csvFile(-1)
	}

	fn _csvFile(&mut self, _invoking_state: i32) -> Result<&'arena CsvFileContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::check_thread_stack!(self._csvFile(_invoking_state));
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| CsvFileContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena CsvFileContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		/*------- Outer Most Alt 1 -------*/
		{
		recog._hdr(8)?;
		_la = recog.base.input.la(1);
		while !((((_la) & !0x3f) == 0 && ((1u64 << _la) & 110) != 0)) && recog.err_handler.sync(&mut recog.base, 10)? {
			_la = recog.base.input.la(1);
		}
		loop {
			{
			{
			recog._row(9)?;
			}
			}
			_la = recog.base.input.la(1);
			if !((((_la) & !0x3f) == 0 && ((1u64 << _la) & 110) != 0)) {break}
		}
		}
		})
	}
}
//------------------- hdr ----------------
pub type HdrContextAll<'input, 'arena, Tok = CommonToken<'input>> = HdrContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_visitable! { CSVVisitor::HdrContext(visit_hdr) }
dbt_antlr_runtime::impl_ctx! { CSVParserNodeKind, HdrContext, HdrContextExt, RULE_hdr }

pub trait HdrContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    fn row(&self) -> Option<&'arena RowContextAll<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> HdrContextAttrs<'input, 'arena, Tok> for HdrContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    fn row(&self) -> Option<&'arena RowContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
}

impl<'input, 'arena, Input, TF> CSVParser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn hdr(&mut self,) -> Result<&'arena HdrContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._hdr(-1)
	}

	fn _hdr(&mut self, _invoking_state: i32) -> Result<&'arena HdrContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| HdrContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena HdrContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		/*------- Outer Most Alt 1 -------*/
		{
		recog._row(14)?;
		}
		})
	}
}
//------------------- row ----------------
pub type RowContextAll<'input, 'arena, Tok = CommonToken<'input>> = RowContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_visitable! { CSVVisitor::RowContext(visit_row) }
dbt_antlr_runtime::impl_ctx! { CSVParserNodeKind, RowContext, RowContextExt, RULE_row }

pub trait RowContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    fn field_all(&self) -> Vec<&'arena FieldContextAll<'input, 'arena, Tok>>;
    fn field(&self, i: usize) -> Option<&'arena FieldContextAll<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> RowContextAttrs<'input, 'arena, Tok> for RowContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    fn field_all(&self) -> Vec<&'arena FieldContextAll<'input, 'arena, Tok>> {
        self.children_of_type().collect()
    }
    fn field(&self, i: usize) -> Option<&'arena FieldContextAll<'input, 'arena, Tok>> {
        self.child_of_type(i)
    }
}

impl<'input, 'arena, Input, TF> CSVParser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn row(&mut self,) -> Result<&'arena RowContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._row(-1)
	}

	fn _row(&mut self, _invoking_state: i32) -> Result<&'arena RowContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| RowContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena RowContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		/*------- Outer Most Alt 1 -------*/
		{
		recog._field(16)?;
		_la = recog.base.input.la(1);
		while !(_la==CSV_T__0) && !(_la==CSV_T__1 || _la==CSV_T__2) && recog.err_handler.sync(&mut recog.base, 21)? {
			_la = recog.base.input.la(1);
		}
		while _la==CSV_T__0 {
			{
			{
			recog.base.match_token(CSV_T__0, 17, &mut recog.err_handler)?;
			recog._field(18)?;
			}
			}
			_la = recog.base.input.la(1);
			while !(_la==CSV_T__0) && !(_la==CSV_T__1 || _la==CSV_T__2) && recog.err_handler.sync(&mut recog.base, 23)? {
				_la = recog.base.input.la(1);
			}
		}
		_la = recog.base.input.la(1);
		while !(_la==CSV_T__1) && !(_la==CSV_T__2) && recog.err_handler.sync(&mut recog.base, 25)? {
			_la = recog.base.input.la(1);
		}
		if _la==CSV_T__1 {
			{
			recog.base.match_token(CSV_T__1, 24, &mut recog.err_handler)?;
			}
		}

		recog.base.match_token(CSV_T__2, 27, &mut recog.err_handler)?;
		}
		})
	}
}
//------------------- field ----------------
pub type FieldContextAll<'input, 'arena, Tok = CommonToken<'input>> = FieldContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_visitable! { CSVVisitor::FieldContext(visit_field) }
dbt_antlr_runtime::impl_ctx! { CSVParserNodeKind, FieldContext, FieldContextExt, RULE_field }

pub trait FieldContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    /// Retrieves first TerminalNode corresponding to token TEXT
    /// Returns `None` if there is no child corresponding to token TEXT
    fn TEXT(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    /// Retrieves first TerminalNode corresponding to token STRING
    /// Returns `None` if there is no child corresponding to token STRING
    fn STRING(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> FieldContextAttrs<'input, 'arena, Tok> for FieldContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    /// Retrieves first TerminalNode corresponding to token TEXT
    /// Returns `None` if there is no child corresponding to token TEXT
    fn TEXT(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(CSV_TEXT, 0)
    }
    /// Retrieves first TerminalNode corresponding to token STRING
    /// Returns `None` if there is no child corresponding to token STRING
    fn STRING(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(CSV_STRING, 0)
    }
}

impl<'input, 'arena, Input, TF> CSVParser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn field(&mut self,) -> Result<&'arena FieldContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._field(-1)
	}

	fn _field(&mut self, _invoking_state: i32) -> Result<&'arena FieldContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| FieldContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena FieldContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		match recog.base.input.la(1) {
		    CSV_TEXT  => {
		        /*------- Outer Most Alt 1 -------*/
		        {
		        recog.base.match_token(CSV_TEXT, 29, &mut recog.err_handler)?;
		        }}
		    CSV_STRING  => {
		        /*------- Outer Most Alt 2 -------*/
		        {
		        recog.base.match_token(CSV_STRING, 30, &mut recog.err_handler)?;
		        }}
		    CSV_T__0 |CSV_T__1 |CSV_T__2  => {
		        /*------- Outer Most Alt 3 -------*/
		        {
		        }}
			_ => Err(ANTLRError::no_alt(&mut recog.base, 32))?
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
    ATN\x01\x01\x07#\x04\0\x04\0\x04\x04\x04\x02\x01\x10\x07\"\x02\x01\
    \x18\x07\"\x02\x01\x18\x07\"\x02\x014\x07!\x05\x03\x01\x04\x01\x03\
    \x02\x04\x04\x02\x01\x01\x08\x11K\x02\x01\x03\x11\x0c\x01\x01\x17!\
    \x02\x13\x02\x01\x01\x17!\x02\x03\x03\n\x01\x15\x02\x01\x03\x03\x04\
    \x05\x02\x01\x03\x08\x01\x06J\x02\x01\x03\x11\x0c\x02\x01\x06\t\x01\
    \x03\x01\x05\x04\x03C\x02\x02\x01\x01\x11\x08\x11\x01\x15\x04\x01\
    \x01-!\x02\x05\x08\x06\x01\x05\x06\x07\x01\x01\x04C\x02\x03\x01\x05\
    \x01\x03\x01\x01\x08\x013A\0\x18\x12\x08\x0e";