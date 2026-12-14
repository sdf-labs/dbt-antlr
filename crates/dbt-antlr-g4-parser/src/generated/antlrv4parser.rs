// Generated from ANTLRv4Parser.g4 by dbt-antlr 0.17
use dbt_antlr_runtime::prelude::*;
use dbt_antlr_runtime::atn::ParserATNSimulatorManager as ATNSimulatorManager;
use super::antlrv4parserlistener::*;
dbt_antlr_runtime::check_version!("0","17");
pub const ANTLRv4Parser_TOKEN_REF:i32=1; 
pub const ANTLRv4Parser_RULE_REF:i32=2; 
pub const ANTLRv4Parser_LEXER_CHAR_SET:i32=3; 
pub const ANTLRv4Parser_DOC_COMMENT:i32=4; 
pub const ANTLRv4Parser_BLOCK_COMMENT:i32=5; 
pub const ANTLRv4Parser_LINE_COMMENT:i32=6; 
pub const ANTLRv4Parser_INT:i32=7; 
pub const ANTLRv4Parser_STRING_LITERAL:i32=8; 
pub const ANTLRv4Parser_UNTERMINATED_STRING_LITERAL:i32=9; 
pub const ANTLRv4Parser_BEGIN_ARGUMENT:i32=10; 
pub const ANTLRv4Parser_ACTION:i32=11; 
pub const ANTLRv4Parser_OPTIONS:i32=12; 
pub const ANTLRv4Parser_TOKENS:i32=13; 
pub const ANTLRv4Parser_CHANNELS:i32=14; 
pub const ANTLRv4Parser_IMPORT:i32=15; 
pub const ANTLRv4Parser_FRAGMENT:i32=16; 
pub const ANTLRv4Parser_LEXER:i32=17; 
pub const ANTLRv4Parser_PARSER:i32=18; 
pub const ANTLRv4Parser_GRAMMAR:i32=19; 
pub const ANTLRv4Parser_PROTECTED:i32=20; 
pub const ANTLRv4Parser_PUBLIC:i32=21; 
pub const ANTLRv4Parser_PRIVATE:i32=22; 
pub const ANTLRv4Parser_RETURNS:i32=23; 
pub const ANTLRv4Parser_LOCALS:i32=24; 
pub const ANTLRv4Parser_THROWS:i32=25; 
pub const ANTLRv4Parser_CATCH:i32=26; 
pub const ANTLRv4Parser_FINALLY:i32=27; 
pub const ANTLRv4Parser_MODE:i32=28; 
pub const ANTLRv4Parser_COLON:i32=29; 
pub const ANTLRv4Parser_COLONCOLON:i32=30; 
pub const ANTLRv4Parser_COMMA:i32=31; 
pub const ANTLRv4Parser_SEMI:i32=32; 
pub const ANTLRv4Parser_LPAREN:i32=33; 
pub const ANTLRv4Parser_RPAREN:i32=34; 
pub const ANTLRv4Parser_RBRACE:i32=35; 
pub const ANTLRv4Parser_RARROW:i32=36; 
pub const ANTLRv4Parser_LT:i32=37; 
pub const ANTLRv4Parser_GT:i32=38; 
pub const ANTLRv4Parser_ASSIGN:i32=39; 
pub const ANTLRv4Parser_QUESTION:i32=40; 
pub const ANTLRv4Parser_STAR:i32=41; 
pub const ANTLRv4Parser_PLUS_ASSIGN:i32=42; 
pub const ANTLRv4Parser_PLUS:i32=43; 
pub const ANTLRv4Parser_OR:i32=44; 
pub const ANTLRv4Parser_DOLLAR:i32=45; 
pub const ANTLRv4Parser_RANGE:i32=46; 
pub const ANTLRv4Parser_DOT:i32=47; 
pub const ANTLRv4Parser_AT:i32=48; 
pub const ANTLRv4Parser_POUND:i32=49; 
pub const ANTLRv4Parser_NOT:i32=50; 
pub const ANTLRv4Parser_ID:i32=51; 
pub const ANTLRv4Parser_WS:i32=52; 
pub const ANTLRv4Parser_END_ARGUMENT:i32=53; 
pub const ANTLRv4Parser_UNTERMINATED_ARGUMENT:i32=54; 
pub const ANTLRv4Parser_ARGUMENT_CONTENT:i32=55; 
pub const ANTLRv4Parser_UNTERMINATED_CHAR_SET:i32=56;
pub const ANTLRv4Parser_EOF:i32=EOF;
pub const RULE_grammarSpec:usize = 0; 
pub const RULE_grammarDecl:usize = 1; 
pub const RULE_grammarType:usize = 2; 
pub const RULE_prequelConstruct:usize = 3; 
pub const RULE_optionsSpec:usize = 4; 
pub const RULE_option:usize = 5; 
pub const RULE_optionValue:usize = 6; 
pub const RULE_delegateGrammars:usize = 7; 
pub const RULE_delegateGrammar:usize = 8; 
pub const RULE_tokensSpec:usize = 9; 
pub const RULE_channelsSpec:usize = 10; 
pub const RULE_idList:usize = 11; 
pub const RULE_action_:usize = 12; 
pub const RULE_actionScopeName:usize = 13; 
pub const RULE_actionBlock:usize = 14; 
pub const RULE_argActionBlock:usize = 15; 
pub const RULE_modeSpec:usize = 16; 
pub const RULE_rules:usize = 17; 
pub const RULE_ruleSpec:usize = 18; 
pub const RULE_parserRuleSpec:usize = 19; 
pub const RULE_exceptionGroup:usize = 20; 
pub const RULE_exceptionHandler:usize = 21; 
pub const RULE_finallyClause:usize = 22; 
pub const RULE_rulePrequel:usize = 23; 
pub const RULE_ruleReturns:usize = 24; 
pub const RULE_throwsSpec:usize = 25; 
pub const RULE_localsSpec:usize = 26; 
pub const RULE_ruleAction:usize = 27; 
pub const RULE_ruleModifiers:usize = 28; 
pub const RULE_ruleModifier:usize = 29; 
pub const RULE_ruleBlock:usize = 30; 
pub const RULE_ruleAltList:usize = 31; 
pub const RULE_labeledAlt:usize = 32; 
pub const RULE_lexerRuleSpec:usize = 33; 
pub const RULE_lexerRuleBlock:usize = 34; 
pub const RULE_lexerAltList:usize = 35; 
pub const RULE_lexerAlt:usize = 36; 
pub const RULE_lexerElements:usize = 37; 
pub const RULE_lexerElement:usize = 38; 
pub const RULE_lexerBlock:usize = 39; 
pub const RULE_lexerCommands:usize = 40; 
pub const RULE_lexerCommand:usize = 41; 
pub const RULE_lexerCommandName:usize = 42; 
pub const RULE_lexerCommandExpr:usize = 43; 
pub const RULE_altList:usize = 44; 
pub const RULE_alternative:usize = 45; 
pub const RULE_element:usize = 46; 
pub const RULE_predicateOptions:usize = 47; 
pub const RULE_predicateOption:usize = 48; 
pub const RULE_labeledElement:usize = 49; 
pub const RULE_ebnf:usize = 50; 
pub const RULE_blockSuffix:usize = 51; 
pub const RULE_ebnfSuffix:usize = 52; 
pub const RULE_lexerAtom:usize = 53; 
pub const RULE_atom:usize = 54; 
pub const RULE_wildcard:usize = 55; 
pub const RULE_notSet:usize = 56; 
pub const RULE_blockSet:usize = 57; 
pub const RULE_setElement:usize = 58; 
pub const RULE_block:usize = 59; 
pub const RULE_ruleref:usize = 60; 
pub const RULE_characterRange:usize = 61; 
pub const RULE_terminalDef:usize = 62; 
pub const RULE_elementOptions:usize = 63; 
pub const RULE_elementOption:usize = 64; 
pub const RULE_identifier:usize = 65; 
pub const RULE_qualifiedIdentifier:usize = 66;
pub const ruleNames: [&'static str; 67] = [
    "grammarSpec", "grammarDecl", "grammarType", "prequelConstruct", "optionsSpec", 
    "option", "optionValue", "delegateGrammars", "delegateGrammar", "tokensSpec", 
    "channelsSpec", "idList", "action_", "actionScopeName", "actionBlock", 
    "argActionBlock", "modeSpec", "rules", "ruleSpec", "parserRuleSpec", 
    "exceptionGroup", "exceptionHandler", "finallyClause", "rulePrequel", 
    "ruleReturns", "throwsSpec", "localsSpec", "ruleAction", "ruleModifiers", 
    "ruleModifier", "ruleBlock", "ruleAltList", "labeledAlt", "lexerRuleSpec", 
    "lexerRuleBlock", "lexerAltList", "lexerAlt", "lexerElements", "lexerElement", 
    "lexerBlock", "lexerCommands", "lexerCommand", "lexerCommandName", "lexerCommandExpr", 
    "altList", "alternative", "element", "predicateOptions", "predicateOption", 
    "labeledElement", "ebnf", "blockSuffix", "ebnfSuffix", "lexerAtom", 
    "atom", "wildcard", "notSet", "blockSet", "setElement", "block", "ruleref", 
    "characterRange", "terminalDef", "elementOptions", "elementOption", 
    "identifier", "qualifiedIdentifier"
];

pub const _LITERAL_NAMES: [Option<&'static str>;51] = [
	None, None, None, None, None, None, None, None, None, None, Some("'['"), 
	None, None, None, None, Some("'import'"), Some("'fragment'"), Some("'lexer'"), 
	Some("'parser'"), Some("'grammar'"), Some("'protected'"), Some("'public'"), 
	Some("'private'"), Some("'returns'"), Some("'locals'"), Some("'throws'"), 
	Some("'catch'"), Some("'finally'"), Some("'mode'"), Some("':'"), Some("'::'"), 
	Some("','"), Some("';'"), Some("'('"), Some("')'"), Some("'}'"), Some("'->'"), 
	Some("'<'"), Some("'>'"), Some("'='"), Some("'?'"), Some("'*'"), Some("'+='"), 
	Some("'+'"), Some("'|'"), Some("'$'"), Some("'..'"), Some("'.'"), Some("'@'"), 
	Some("'#'"), Some("'~'")
];
pub const _SYMBOLIC_NAMES: [Option<&'static str>;57]  = [
	None, Some("TOKEN_REF"), Some("RULE_REF"), Some("LEXER_CHAR_SET"), Some("DOC_COMMENT"), 
	Some("BLOCK_COMMENT"), Some("LINE_COMMENT"), Some("INT"), Some("STRING_LITERAL"), 
	Some("UNTERMINATED_STRING_LITERAL"), Some("BEGIN_ARGUMENT"), Some("ACTION"), 
	Some("OPTIONS"), Some("TOKENS"), Some("CHANNELS"), Some("IMPORT"), Some("FRAGMENT"), 
	Some("LEXER"), Some("PARSER"), Some("GRAMMAR"), Some("PROTECTED"), Some("PUBLIC"), 
	Some("PRIVATE"), Some("RETURNS"), Some("LOCALS"), Some("THROWS"), Some("CATCH"), 
	Some("FINALLY"), Some("MODE"), Some("COLON"), Some("COLONCOLON"), Some("COMMA"), 
	Some("SEMI"), Some("LPAREN"), Some("RPAREN"), Some("RBRACE"), Some("RARROW"), 
	Some("LT"), Some("GT"), Some("ASSIGN"), Some("QUESTION"), Some("STAR"), 
	Some("PLUS_ASSIGN"), Some("PLUS"), Some("OR"), Some("DOLLAR"), Some("RANGE"), 
	Some("DOT"), Some("AT"), Some("POUND"), Some("NOT"), Some("ID"), Some("WS"), 
	Some("END_ARGUMENT"), Some("UNTERMINATED_ARGUMENT"), Some("ARGUMENT_CONTENT"), 
	Some("UNTERMINATED_CHAR_SET")
];

static VOCABULARY: LazyLock<Box<dyn Vocabulary>> = LazyLock::new(|| Box::new(VocabularyImpl::new(_LITERAL_NAMES.iter(), _SYMBOLIC_NAMES.iter(), None)));

pub type BaseParserType<'input, 'arena, Input, TF> = BaseParser<'input, 'arena, ANTLRv4ParserExt<'input, 'arena>, ANTLRv4ParserNodeKind, Input, TF>;
pub fn parser_simulator_manager() -> &'static ATNSimulatorManager { &ATN_SIMULATOR_MANAGER }

pub struct ANTLRv4Parser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
	base: BaseParserType<'input, 'arena, Input, TF>,
    err_handler: ErrorStrategyDelegate<'input, 'arena, TF, BaseParserType<'input, 'arena, Input, TF>>,
}

impl<'input, 'arena, Input, TF> ANTLRv4Parser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    fn with_delegate(arena: &'arena Arena, input: Input, err_handler: ErrorStrategyDelegate<'input, 'arena, TF, BaseParserType<'input, 'arena, Input, TF>>) -> Self {
		Self {
			base: BaseParser::new_base_parser(
				arena, input,
				ANTLRv4ParserExt {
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
        L: ANTLRv4ParserListener<'arena, TF::Tok> + 'static,
    {
        let id = ListenerId::new(&listener);
        self.base.add_dyn_parse_listener(listener);
        id
    }
}
pub struct ANTLRv4ParserTreeWalker;
impl ANTLRv4ParserTreeWalker
{
    pub fn walk<'input, 'arena, Tok, L, T>(
        listener: Box<L>,
        tree: &'arena T,
    ) -> Result<Box<L>, ANTLRError>
    where
        'input: 'arena,
        L: ANTLRv4ParserListener<'arena, Tok> + 'static,
        T: NodeInner<'input, 'arena, ANTLRv4ParserNodeKind, Tok>,
        Tok: Token + 'input,
    {
        let listener_ptr = Box::into_raw(listener);
        let listener = unsafe { Box::from_raw(listener_ptr as *mut <ANTLRv4ParserNodeKind as NodeKindType<Tok>>::Listener) };
        let listener = ParseTreeWalker::walk(listener, tree.as_node())?;
        Ok(unsafe { Box::from_raw(Box::into_raw(listener) as *mut L) } )
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u16)]
pub enum ANTLRv4ParserNodeKind {
    Error = 0,
    Terminal = 1,
    GrammarSpecContext = 2,
    GrammarDeclContext = 3,
    GrammarTypeContext = 4,
    PrequelConstructContext = 5,
    OptionsSpecContext = 6,
    OptionContext = 7,
    OptionValueContext = 8,
    DelegateGrammarsContext = 9,
    DelegateGrammarContext = 10,
    TokensSpecContext = 11,
    ChannelsSpecContext = 12,
    IdListContext = 13,
    Action_Context = 14,
    ActionScopeNameContext = 15,
    ActionBlockContext = 16,
    ArgActionBlockContext = 17,
    ModeSpecContext = 18,
    RulesContext = 19,
    RuleSpecContext = 20,
    ParserRuleSpecContext = 21,
    ExceptionGroupContext = 22,
    ExceptionHandlerContext = 23,
    FinallyClauseContext = 24,
    RulePrequelContext = 25,
    RuleReturnsContext = 26,
    ThrowsSpecContext = 27,
    LocalsSpecContext = 28,
    RuleActionContext = 29,
    RuleModifiersContext = 30,
    RuleModifierContext = 31,
    RuleBlockContext = 32,
    RuleAltListContext = 33,
    LabeledAltContext = 34,
    LexerRuleSpecContext = 35,
    LexerRuleBlockContext = 36,
    LexerAltListContext = 37,
    LexerAltContext = 38,
    LexerElementsContext = 39,
    LexerElementContext = 40,
    LexerBlockContext = 41,
    LexerCommandsContext = 42,
    LexerCommandContext = 43,
    LexerCommandNameContext = 44,
    LexerCommandExprContext = 45,
    AltListContext = 46,
    AlternativeContext = 47,
    ElementContext = 48,
    PredicateOptionsContext = 49,
    PredicateOptionContext = 50,
    LabeledElementContext = 51,
    EbnfContext = 52,
    BlockSuffixContext = 53,
    EbnfSuffixContext = 54,
    LexerAtomContext = 55,
    AtomContext = 56,
    WildcardContext = 57,
    NotSetContext = 58,
    BlockSetContext = 59,
    SetElementContext = 60,
    BlockContext = 61,
    RulerefContext = 62,
    CharacterRangeContext = 63,
    TerminalDefContext = 64,
    ElementOptionsContext = 65,
    ElementOptionContext = 66,
    IdentifierContext = 67,
    QualifiedIdentifierContext = 68,
}
pub type ANTLRv4ParserNode<'input, 'arena, Tok = CommonToken<'input>> = TreeNode<'input, 'arena, ANTLRv4ParserNodeKind, Tok>;

dbt_antlr_runtime::impl_deref! { parser => ANTLRv4Parser }
dbt_antlr_runtime::impl_node_kind! { ANTLRv4ParserNodeKind {
; GrammarSpecContext(enter_grammarSpec, exit_grammarSpec, ), GrammarDeclContext(enter_grammarDecl, exit_grammarDecl, ), GrammarTypeContext(enter_grammarType, exit_grammarType, ), PrequelConstructContext(enter_prequelConstruct, exit_prequelConstruct, ), OptionsSpecContext(enter_optionsSpec, exit_optionsSpec, ), OptionContext(enter_option, exit_option, ), OptionValueContext(enter_optionValue, exit_optionValue, ), DelegateGrammarsContext(enter_delegateGrammars, exit_delegateGrammars, ), DelegateGrammarContext(enter_delegateGrammar, exit_delegateGrammar, ), TokensSpecContext(enter_tokensSpec, exit_tokensSpec, ), ChannelsSpecContext(enter_channelsSpec, exit_channelsSpec, ), IdListContext(enter_idList, exit_idList, ), Action_Context(enter_action_, exit_action_, ), ActionScopeNameContext(enter_actionScopeName, exit_actionScopeName, ), ActionBlockContext(enter_actionBlock, exit_actionBlock, ), ArgActionBlockContext(enter_argActionBlock, exit_argActionBlock, ), ModeSpecContext(enter_modeSpec, exit_modeSpec, ), RulesContext(enter_rules, exit_rules, ), RuleSpecContext(enter_ruleSpec, exit_ruleSpec, ), ParserRuleSpecContext(enter_parserRuleSpec, exit_parserRuleSpec, ), ExceptionGroupContext(enter_exceptionGroup, exit_exceptionGroup, ), ExceptionHandlerContext(enter_exceptionHandler, exit_exceptionHandler, ), FinallyClauseContext(enter_finallyClause, exit_finallyClause, ), RulePrequelContext(enter_rulePrequel, exit_rulePrequel, ), RuleReturnsContext(enter_ruleReturns, exit_ruleReturns, ), ThrowsSpecContext(enter_throwsSpec, exit_throwsSpec, ), LocalsSpecContext(enter_localsSpec, exit_localsSpec, ), RuleActionContext(enter_ruleAction, exit_ruleAction, ), RuleModifiersContext(enter_ruleModifiers, exit_ruleModifiers, ), RuleModifierContext(enter_ruleModifier, exit_ruleModifier, ), RuleBlockContext(enter_ruleBlock, exit_ruleBlock, ), RuleAltListContext(enter_ruleAltList, exit_ruleAltList, ), LabeledAltContext(enter_labeledAlt, exit_labeledAlt, ), LexerRuleSpecContext(enter_lexerRuleSpec, exit_lexerRuleSpec, ), LexerRuleBlockContext(enter_lexerRuleBlock, exit_lexerRuleBlock, ), LexerAltListContext(enter_lexerAltList, exit_lexerAltList, ), LexerAltContext(enter_lexerAlt, exit_lexerAlt, ), LexerElementsContext(enter_lexerElements, exit_lexerElements, ), LexerElementContext(enter_lexerElement, exit_lexerElement, ), LexerBlockContext(enter_lexerBlock, exit_lexerBlock, ), LexerCommandsContext(enter_lexerCommands, exit_lexerCommands, ), LexerCommandContext(enter_lexerCommand, exit_lexerCommand, ), LexerCommandNameContext(enter_lexerCommandName, exit_lexerCommandName, ), LexerCommandExprContext(enter_lexerCommandExpr, exit_lexerCommandExpr, ), AltListContext(enter_altList, exit_altList, ), AlternativeContext(enter_alternative, exit_alternative, ), ElementContext(enter_element, exit_element, ), PredicateOptionsContext(enter_predicateOptions, exit_predicateOptions, ), PredicateOptionContext(enter_predicateOption, exit_predicateOption, ), LabeledElementContext(enter_labeledElement, exit_labeledElement, ), EbnfContext(enter_ebnf, exit_ebnf, ), BlockSuffixContext(enter_blockSuffix, exit_blockSuffix, ), EbnfSuffixContext(enter_ebnfSuffix, exit_ebnfSuffix, ), LexerAtomContext(enter_lexerAtom, exit_lexerAtom, ), AtomContext(enter_atom, exit_atom, ), WildcardContext(enter_wildcard, exit_wildcard, ), NotSetContext(enter_notSet, exit_notSet, ), BlockSetContext(enter_blockSet, exit_blockSet, ), SetElementContext(enter_setElement, exit_setElement, ), BlockContext(enter_block, exit_block, ), RulerefContext(enter_ruleref, exit_ruleref, ), CharacterRangeContext(enter_characterRange, exit_characterRange, ), TerminalDefContext(enter_terminalDef, exit_terminalDef, ), ElementOptionsContext(enter_elementOptions, exit_elementOptions, ), ElementOptionContext(enter_elementOption, exit_elementOption, ), IdentifierContext(enter_identifier, exit_identifier, ), QualifiedIdentifierContext(enter_qualifiedIdentifier, exit_qualifiedIdentifier, ), 
    }; listener = dyn ANTLRv4ParserListener<'arena, Tok>,
}

pub struct ANTLRv4ParserExt<'input, 'arena> {
	_pd: PhantomData<(&'input str, &'arena ())>,
}

impl<'input, 'arena> ANTLRv4ParserExt<'input, 'arena> {
}

dbt_antlr_runtime::impl_parser_recog! { ANTLRv4ParserExt, ANTLRv4ParserNodeKind, "ANTLRv4Parser.g4" }

//------------------- grammarSpec ----------------
pub type GrammarSpecContextAll<'input, 'arena, Tok = CommonToken<'input>> = GrammarSpecContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { ANTLRv4ParserNodeKind, GrammarSpecContext, GrammarSpecContextExt, RULE_grammarSpec }

pub trait GrammarSpecContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    fn grammarDecl(&self) -> Option<&'arena GrammarDeclContextAll<'input, 'arena, Tok>>;
    fn rules(&self) -> Option<&'arena RulesContextAll<'input, 'arena, Tok>>;
    /// Retrieves first TerminalNode corresponding to token EOF
    /// Returns `None` if there is no child corresponding to token EOF
    fn EOF(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    fn prequelConstruct_all(&self) -> Vec<&'arena PrequelConstructContextAll<'input, 'arena, Tok>>;
    fn prequelConstruct(&self, i: usize) -> Option<&'arena PrequelConstructContextAll<'input, 'arena, Tok>>;
    fn modeSpec_all(&self) -> Vec<&'arena ModeSpecContextAll<'input, 'arena, Tok>>;
    fn modeSpec(&self, i: usize) -> Option<&'arena ModeSpecContextAll<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> GrammarSpecContextAttrs<'input, 'arena, Tok> for GrammarSpecContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    fn grammarDecl(&self) -> Option<&'arena GrammarDeclContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    fn rules(&self) -> Option<&'arena RulesContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    /// Retrieves first TerminalNode corresponding to token EOF
    /// Returns `None` if there is no child corresponding to token EOF
    fn EOF(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_EOF, 0)
    }
    fn prequelConstruct_all(&self) -> Vec<&'arena PrequelConstructContextAll<'input, 'arena, Tok>> {
        self.children_of_type().collect()
    }
    fn prequelConstruct(&self, i: usize) -> Option<&'arena PrequelConstructContextAll<'input, 'arena, Tok>> {
        self.child_of_type(i)
    }
    fn modeSpec_all(&self) -> Vec<&'arena ModeSpecContextAll<'input, 'arena, Tok>> {
        self.children_of_type().collect()
    }
    fn modeSpec(&self, i: usize) -> Option<&'arena ModeSpecContextAll<'input, 'arena, Tok>> {
        self.child_of_type(i)
    }
}

impl<'input, 'arena, Input, TF> ANTLRv4Parser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn grammarSpec(&mut self,) -> Result<&'arena GrammarSpecContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._grammarSpec(-1)
	}

	fn _grammarSpec(&mut self, _invoking_state: i32) -> Result<&'arena GrammarSpecContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::check_thread_stack!(self._grammarSpec(_invoking_state));
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| GrammarSpecContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena GrammarSpecContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		/*------- Outer Most Alt 1 -------*/
		{
		recog._grammarDecl(134)?;
		_la = recog.base.input.la(1);
		while !((((_la) & !0x3f) == 0 && ((1u64 << _la) & 61440) != 0) || _la==ANTLRv4Parser_AT) && !(((((_la - -1)) & !0x3f) == 0 && ((1u64 << (_la - -1)) & 551682061) != 0)) && recog.err_handler.sync(&mut recog.base, 138)? {
			_la = recog.base.input.la(1);
		}
		while (((_la) & !0x3f) == 0 && ((1u64 << _la) & 61440) != 0) || _la==ANTLRv4Parser_AT {
			{
			{
			recog._prequelConstruct(135)?;
			}
			}
			_la = recog.base.input.la(1);
			while !((((_la) & !0x3f) == 0 && ((1u64 << _la) & 61440) != 0) || _la==ANTLRv4Parser_AT) && !(((((_la - -1)) & !0x3f) == 0 && ((1u64 << (_la - -1)) & 551682061) != 0)) && recog.err_handler.sync(&mut recog.base, 140)? {
				_la = recog.base.input.la(1);
			}
		}
		recog._rules(141)?;
		_la = recog.base.input.la(1);
		while !(_la==ANTLRv4Parser_MODE) && !(_la==ANTLRv4Parser_EOF) && recog.err_handler.sync(&mut recog.base, 145)? {
			_la = recog.base.input.la(1);
		}
		while _la==ANTLRv4Parser_MODE {
			{
			{
			recog._modeSpec(142)?;
			}
			}
			_la = recog.base.input.la(1);
			while !(_la==ANTLRv4Parser_MODE) && !(_la==ANTLRv4Parser_EOF) && recog.err_handler.sync(&mut recog.base, 147)? {
				_la = recog.base.input.la(1);
			}
		}
		recog.base.match_token(ANTLRv4Parser_EOF, 148, &mut recog.err_handler)?;
		}
		})
	}
}
//------------------- grammarDecl ----------------
pub type GrammarDeclContextAll<'input, 'arena, Tok = CommonToken<'input>> = GrammarDeclContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { ANTLRv4ParserNodeKind, GrammarDeclContext, GrammarDeclContextExt, RULE_grammarDecl }

pub trait GrammarDeclContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    fn grammarType(&self) -> Option<&'arena GrammarTypeContextAll<'input, 'arena, Tok>>;
    fn identifier(&self) -> Option<&'arena IdentifierContextAll<'input, 'arena, Tok>>;
    /// Retrieves first TerminalNode corresponding to token SEMI
    /// Returns `None` if there is no child corresponding to token SEMI
    fn SEMI(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> GrammarDeclContextAttrs<'input, 'arena, Tok> for GrammarDeclContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    fn grammarType(&self) -> Option<&'arena GrammarTypeContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    fn identifier(&self) -> Option<&'arena IdentifierContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    /// Retrieves first TerminalNode corresponding to token SEMI
    /// Returns `None` if there is no child corresponding to token SEMI
    fn SEMI(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_SEMI, 0)
    }
}

impl<'input, 'arena, Input, TF> ANTLRv4Parser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn grammarDecl(&mut self,) -> Result<&'arena GrammarDeclContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._grammarDecl(-1)
	}

	fn _grammarDecl(&mut self, _invoking_state: i32) -> Result<&'arena GrammarDeclContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| GrammarDeclContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena GrammarDeclContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		/*------- Outer Most Alt 1 -------*/
		{
		recog._grammarType(150)?;
		recog._identifier(151)?;
		recog.base.match_token(ANTLRv4Parser_SEMI, 152, &mut recog.err_handler)?;
		}
		})
	}
}
//------------------- grammarType ----------------
pub type GrammarTypeContextAll<'input, 'arena, Tok = CommonToken<'input>> = GrammarTypeContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { ANTLRv4ParserNodeKind, GrammarTypeContext, GrammarTypeContextExt, RULE_grammarType }

pub trait GrammarTypeContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    /// Retrieves first TerminalNode corresponding to token LEXER
    /// Returns `None` if there is no child corresponding to token LEXER
    fn LEXER(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    /// Retrieves first TerminalNode corresponding to token GRAMMAR
    /// Returns `None` if there is no child corresponding to token GRAMMAR
    fn GRAMMAR(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    /// Retrieves first TerminalNode corresponding to token PARSER
    /// Returns `None` if there is no child corresponding to token PARSER
    fn PARSER(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> GrammarTypeContextAttrs<'input, 'arena, Tok> for GrammarTypeContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    /// Retrieves first TerminalNode corresponding to token LEXER
    /// Returns `None` if there is no child corresponding to token LEXER
    fn LEXER(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_LEXER, 0)
    }
    /// Retrieves first TerminalNode corresponding to token GRAMMAR
    /// Returns `None` if there is no child corresponding to token GRAMMAR
    fn GRAMMAR(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_GRAMMAR, 0)
    }
    /// Retrieves first TerminalNode corresponding to token PARSER
    /// Returns `None` if there is no child corresponding to token PARSER
    fn PARSER(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_PARSER, 0)
    }
}

impl<'input, 'arena, Input, TF> ANTLRv4Parser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn grammarType(&mut self,) -> Result<&'arena GrammarTypeContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._grammarType(-1)
	}

	fn _grammarType(&mut self, _invoking_state: i32) -> Result<&'arena GrammarTypeContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| GrammarTypeContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena GrammarTypeContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		loop {
		match recog.base.input.la(1) {
		    ANTLRv4Parser_LEXER  => {
		        /*------- Outer Most Alt 1 -------*/
		        {
		        recog.base.match_token(ANTLRv4Parser_LEXER, 154, &mut recog.err_handler)?;
		        recog.base.match_token(ANTLRv4Parser_GRAMMAR, 155, &mut recog.err_handler)?;
		        }}
		    ANTLRv4Parser_PARSER  => {
		        /*------- Outer Most Alt 2 -------*/
		        {
		        recog.base.match_token(ANTLRv4Parser_PARSER, 156, &mut recog.err_handler)?;
		        recog.base.match_token(ANTLRv4Parser_GRAMMAR, 157, &mut recog.err_handler)?;
		        }}
		    ANTLRv4Parser_GRAMMAR  => {
		        /*------- Outer Most Alt 3 -------*/
		        {
		        recog.base.match_token(ANTLRv4Parser_GRAMMAR, 158, &mut recog.err_handler)?;
		        }}
			_ => {
				recog.base.sync_or_no_alt(159, &mut recog.err_handler)?;
				continue
			}
		}
		break
		}
		})
	}
}
//------------------- prequelConstruct ----------------
pub type PrequelConstructContextAll<'input, 'arena, Tok = CommonToken<'input>> = PrequelConstructContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { ANTLRv4ParserNodeKind, PrequelConstructContext, PrequelConstructContextExt, RULE_prequelConstruct }

pub trait PrequelConstructContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    fn optionsSpec(&self) -> Option<&'arena OptionsSpecContextAll<'input, 'arena, Tok>>;
    fn delegateGrammars(&self) -> Option<&'arena DelegateGrammarsContextAll<'input, 'arena, Tok>>;
    fn tokensSpec(&self) -> Option<&'arena TokensSpecContextAll<'input, 'arena, Tok>>;
    fn channelsSpec(&self) -> Option<&'arena ChannelsSpecContextAll<'input, 'arena, Tok>>;
    fn action_(&self) -> Option<&'arena Action_ContextAll<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> PrequelConstructContextAttrs<'input, 'arena, Tok> for PrequelConstructContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    fn optionsSpec(&self) -> Option<&'arena OptionsSpecContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    fn delegateGrammars(&self) -> Option<&'arena DelegateGrammarsContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    fn tokensSpec(&self) -> Option<&'arena TokensSpecContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    fn channelsSpec(&self) -> Option<&'arena ChannelsSpecContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    fn action_(&self) -> Option<&'arena Action_ContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
}

impl<'input, 'arena, Input, TF> ANTLRv4Parser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn prequelConstruct(&mut self,) -> Result<&'arena PrequelConstructContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._prequelConstruct(-1)
	}

	fn _prequelConstruct(&mut self, _invoking_state: i32) -> Result<&'arena PrequelConstructContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::check_thread_stack!(self._prequelConstruct(_invoking_state));
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| PrequelConstructContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena PrequelConstructContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		loop {
		match recog.base.input.la(1) {
		    ANTLRv4Parser_OPTIONS  => {
		        /*------- Outer Most Alt 1 -------*/
		        {
		        recog._optionsSpec(161)?;
		        }}
		    ANTLRv4Parser_IMPORT  => {
		        /*------- Outer Most Alt 2 -------*/
		        {
		        recog._delegateGrammars(162)?;
		        }}
		    ANTLRv4Parser_TOKENS  => {
		        /*------- Outer Most Alt 3 -------*/
		        {
		        recog._tokensSpec(163)?;
		        }}
		    ANTLRv4Parser_CHANNELS  => {
		        /*------- Outer Most Alt 4 -------*/
		        {
		        recog._channelsSpec(164)?;
		        }}
		    ANTLRv4Parser_AT  => {
		        /*------- Outer Most Alt 5 -------*/
		        {
		        recog._action_(165)?;
		        }}
			_ => {
				recog.base.sync_or_no_alt(166, &mut recog.err_handler)?;
				continue
			}
		}
		break
		}
		})
	}
}
//------------------- optionsSpec ----------------
pub type OptionsSpecContextAll<'input, 'arena, Tok = CommonToken<'input>> = OptionsSpecContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { ANTLRv4ParserNodeKind, OptionsSpecContext, OptionsSpecContextExt, RULE_optionsSpec }

pub trait OptionsSpecContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    /// Retrieves first TerminalNode corresponding to token OPTIONS
    /// Returns `None` if there is no child corresponding to token OPTIONS
    fn OPTIONS(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    /// Retrieves first TerminalNode corresponding to token RBRACE
    /// Returns `None` if there is no child corresponding to token RBRACE
    fn RBRACE(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    fn option_all(&self) -> Vec<&'arena OptionContextAll<'input, 'arena, Tok>>;
    fn option(&self, i: usize) -> Option<&'arena OptionContextAll<'input, 'arena, Tok>>;
    /// Retrieves all `TerminalNode`s corresponding to token SEMI in current rule
    fn SEMI_all(&self) -> Vec<&'arena TerminalNode<'input, 'arena, Tok>>;
    /// Retrieves 'i'th TerminalNode corresponding to token SEMI, starting from 0.
    /// Returns `None` if number of children corresponding to token SEMI is less than or equal to `i`.
    fn SEMI(&self, i: usize) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> OptionsSpecContextAttrs<'input, 'arena, Tok> for OptionsSpecContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    /// Retrieves first TerminalNode corresponding to token OPTIONS
    /// Returns `None` if there is no child corresponding to token OPTIONS
    fn OPTIONS(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_OPTIONS, 0)
    }
    /// Retrieves first TerminalNode corresponding to token RBRACE
    /// Returns `None` if there is no child corresponding to token RBRACE
    fn RBRACE(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_RBRACE, 0)
    }
    fn option_all(&self) -> Vec<&'arena OptionContextAll<'input, 'arena, Tok>> {
        self.children_of_type().collect()
    }
    fn option(&self, i: usize) -> Option<&'arena OptionContextAll<'input, 'arena, Tok>> {
        self.child_of_type(i)
    }
    /// Retrieves all `TerminalNode`s corresponding to token SEMI in current rule
    fn SEMI_all(&self) -> Vec<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.tokens_of_type(ANTLRv4Parser_SEMI).collect()
    }
    /// Retrieves 'i'th TerminalNode corresponding to token SEMI, starting from 0.
    /// Returns `None` if number of children corresponding to token SEMI is less than or equal to `i`.
    fn SEMI(&self, i: usize) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_SEMI, i)
    }
}

impl<'input, 'arena, Input, TF> ANTLRv4Parser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn optionsSpec(&mut self,) -> Result<&'arena OptionsSpecContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._optionsSpec(-1)
	}

	fn _optionsSpec(&mut self, _invoking_state: i32) -> Result<&'arena OptionsSpecContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::check_thread_stack!(self._optionsSpec(_invoking_state));
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| OptionsSpecContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena OptionsSpecContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		/*------- Outer Most Alt 1 -------*/
		{
		recog.base.match_token(ANTLRv4Parser_OPTIONS, 168, &mut recog.err_handler)?;
		_la = recog.base.input.la(1);
		while !(_la==ANTLRv4Parser_TOKEN_REF || _la==ANTLRv4Parser_RULE_REF) && !(_la==ANTLRv4Parser_RBRACE) && recog.err_handler.sync(&mut recog.base, 174)? {
			_la = recog.base.input.la(1);
		}
		while _la==ANTLRv4Parser_TOKEN_REF || _la==ANTLRv4Parser_RULE_REF {
			{
			{
			recog._option(169)?;
			recog.base.match_token(ANTLRv4Parser_SEMI, 170, &mut recog.err_handler)?;
			}
			}
			_la = recog.base.input.la(1);
			while !(_la==ANTLRv4Parser_TOKEN_REF || _la==ANTLRv4Parser_RULE_REF) && !(_la==ANTLRv4Parser_RBRACE) && recog.err_handler.sync(&mut recog.base, 176)? {
				_la = recog.base.input.la(1);
			}
		}
		recog.base.match_token(ANTLRv4Parser_RBRACE, 177, &mut recog.err_handler)?;
		}
		})
	}
}
//------------------- option ----------------
pub type OptionContextAll<'input, 'arena, Tok = CommonToken<'input>> = OptionContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { ANTLRv4ParserNodeKind, OptionContext, OptionContextExt, RULE_option }

pub trait OptionContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    fn identifier(&self) -> Option<&'arena IdentifierContextAll<'input, 'arena, Tok>>;
    /// Retrieves first TerminalNode corresponding to token ASSIGN
    /// Returns `None` if there is no child corresponding to token ASSIGN
    fn ASSIGN(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    fn optionValue(&self) -> Option<&'arena OptionValueContextAll<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> OptionContextAttrs<'input, 'arena, Tok> for OptionContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    fn identifier(&self) -> Option<&'arena IdentifierContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    /// Retrieves first TerminalNode corresponding to token ASSIGN
    /// Returns `None` if there is no child corresponding to token ASSIGN
    fn ASSIGN(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_ASSIGN, 0)
    }
    fn optionValue(&self) -> Option<&'arena OptionValueContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
}

impl<'input, 'arena, Input, TF> ANTLRv4Parser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn option(&mut self,) -> Result<&'arena OptionContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._option(-1)
	}

	fn _option(&mut self, _invoking_state: i32) -> Result<&'arena OptionContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| OptionContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena OptionContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		/*------- Outer Most Alt 1 -------*/
		{
		recog._identifier(179)?;
		recog.base.match_token(ANTLRv4Parser_ASSIGN, 180, &mut recog.err_handler)?;
		recog._optionValue(181)?;
		}
		})
	}
}
//------------------- optionValue ----------------
pub type OptionValueContextAll<'input, 'arena, Tok = CommonToken<'input>> = OptionValueContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { ANTLRv4ParserNodeKind, OptionValueContext, OptionValueContextExt, RULE_optionValue }

pub trait OptionValueContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    fn identifier_all(&self) -> Vec<&'arena IdentifierContextAll<'input, 'arena, Tok>>;
    fn identifier(&self, i: usize) -> Option<&'arena IdentifierContextAll<'input, 'arena, Tok>>;
    /// Retrieves all `TerminalNode`s corresponding to token DOT in current rule
    fn DOT_all(&self) -> Vec<&'arena TerminalNode<'input, 'arena, Tok>>;
    /// Retrieves 'i'th TerminalNode corresponding to token DOT, starting from 0.
    /// Returns `None` if number of children corresponding to token DOT is less than or equal to `i`.
    fn DOT(&self, i: usize) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    /// Retrieves first TerminalNode corresponding to token STRING_LITERAL
    /// Returns `None` if there is no child corresponding to token STRING_LITERAL
    fn STRING_LITERAL(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    fn actionBlock(&self) -> Option<&'arena ActionBlockContextAll<'input, 'arena, Tok>>;
    /// Retrieves first TerminalNode corresponding to token INT
    /// Returns `None` if there is no child corresponding to token INT
    fn INT(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> OptionValueContextAttrs<'input, 'arena, Tok> for OptionValueContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    fn identifier_all(&self) -> Vec<&'arena IdentifierContextAll<'input, 'arena, Tok>> {
        self.children_of_type().collect()
    }
    fn identifier(&self, i: usize) -> Option<&'arena IdentifierContextAll<'input, 'arena, Tok>> {
        self.child_of_type(i)
    }
    /// Retrieves all `TerminalNode`s corresponding to token DOT in current rule
    fn DOT_all(&self) -> Vec<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.tokens_of_type(ANTLRv4Parser_DOT).collect()
    }
    /// Retrieves 'i'th TerminalNode corresponding to token DOT, starting from 0.
    /// Returns `None` if number of children corresponding to token DOT is less than or equal to `i`.
    fn DOT(&self, i: usize) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_DOT, i)
    }
    /// Retrieves first TerminalNode corresponding to token STRING_LITERAL
    /// Returns `None` if there is no child corresponding to token STRING_LITERAL
    fn STRING_LITERAL(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_STRING_LITERAL, 0)
    }
    fn actionBlock(&self) -> Option<&'arena ActionBlockContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    /// Retrieves first TerminalNode corresponding to token INT
    /// Returns `None` if there is no child corresponding to token INT
    fn INT(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_INT, 0)
    }
}

impl<'input, 'arena, Input, TF> ANTLRv4Parser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn optionValue(&mut self,) -> Result<&'arena OptionValueContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._optionValue(-1)
	}

	fn _optionValue(&mut self, _invoking_state: i32) -> Result<&'arena OptionValueContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| OptionValueContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena OptionValueContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		loop {
		match recog.base.input.la(1) {
		    ANTLRv4Parser_TOKEN_REF |ANTLRv4Parser_RULE_REF  => {
		        /*------- Outer Most Alt 1 -------*/
		        {
		        recog._identifier(183)?;
		        _la = recog.base.input.la(1);
		        while _la==ANTLRv4Parser_DOT {
		        	{
		        	{
		        	recog.base.match_token(ANTLRv4Parser_DOT, 184, &mut recog.err_handler)?;
		        	recog._identifier(185)?;
		        	}
		        	}
		        	_la = recog.base.input.la(1);
		        }
		        }}
		    ANTLRv4Parser_STRING_LITERAL  => {
		        /*------- Outer Most Alt 2 -------*/
		        {
		        recog.base.match_token(ANTLRv4Parser_STRING_LITERAL, 191, &mut recog.err_handler)?;
		        }}
		    ANTLRv4Parser_ACTION  => {
		        /*------- Outer Most Alt 3 -------*/
		        {
		        recog._actionBlock(192)?;
		        }}
		    ANTLRv4Parser_INT  => {
		        /*------- Outer Most Alt 4 -------*/
		        {
		        recog.base.match_token(ANTLRv4Parser_INT, 193, &mut recog.err_handler)?;
		        }}
			_ => {
				recog.base.sync_or_no_alt(194, &mut recog.err_handler)?;
				continue
			}
		}
		break
		}
		})
	}
}
//------------------- delegateGrammars ----------------
pub type DelegateGrammarsContextAll<'input, 'arena, Tok = CommonToken<'input>> = DelegateGrammarsContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { ANTLRv4ParserNodeKind, DelegateGrammarsContext, DelegateGrammarsContextExt, RULE_delegateGrammars }

pub trait DelegateGrammarsContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    /// Retrieves first TerminalNode corresponding to token IMPORT
    /// Returns `None` if there is no child corresponding to token IMPORT
    fn IMPORT(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    fn delegateGrammar_all(&self) -> Vec<&'arena DelegateGrammarContextAll<'input, 'arena, Tok>>;
    fn delegateGrammar(&self, i: usize) -> Option<&'arena DelegateGrammarContextAll<'input, 'arena, Tok>>;
    /// Retrieves first TerminalNode corresponding to token SEMI
    /// Returns `None` if there is no child corresponding to token SEMI
    fn SEMI(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    /// Retrieves all `TerminalNode`s corresponding to token COMMA in current rule
    fn COMMA_all(&self) -> Vec<&'arena TerminalNode<'input, 'arena, Tok>>;
    /// Retrieves 'i'th TerminalNode corresponding to token COMMA, starting from 0.
    /// Returns `None` if number of children corresponding to token COMMA is less than or equal to `i`.
    fn COMMA(&self, i: usize) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> DelegateGrammarsContextAttrs<'input, 'arena, Tok> for DelegateGrammarsContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    /// Retrieves first TerminalNode corresponding to token IMPORT
    /// Returns `None` if there is no child corresponding to token IMPORT
    fn IMPORT(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_IMPORT, 0)
    }
    fn delegateGrammar_all(&self) -> Vec<&'arena DelegateGrammarContextAll<'input, 'arena, Tok>> {
        self.children_of_type().collect()
    }
    fn delegateGrammar(&self, i: usize) -> Option<&'arena DelegateGrammarContextAll<'input, 'arena, Tok>> {
        self.child_of_type(i)
    }
    /// Retrieves first TerminalNode corresponding to token SEMI
    /// Returns `None` if there is no child corresponding to token SEMI
    fn SEMI(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_SEMI, 0)
    }
    /// Retrieves all `TerminalNode`s corresponding to token COMMA in current rule
    fn COMMA_all(&self) -> Vec<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.tokens_of_type(ANTLRv4Parser_COMMA).collect()
    }
    /// Retrieves 'i'th TerminalNode corresponding to token COMMA, starting from 0.
    /// Returns `None` if number of children corresponding to token COMMA is less than or equal to `i`.
    fn COMMA(&self, i: usize) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_COMMA, i)
    }
}

impl<'input, 'arena, Input, TF> ANTLRv4Parser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn delegateGrammars(&mut self,) -> Result<&'arena DelegateGrammarsContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._delegateGrammars(-1)
	}

	fn _delegateGrammars(&mut self, _invoking_state: i32) -> Result<&'arena DelegateGrammarsContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| DelegateGrammarsContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena DelegateGrammarsContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		/*------- Outer Most Alt 1 -------*/
		{
		recog.base.match_token(ANTLRv4Parser_IMPORT, 196, &mut recog.err_handler)?;
		recog._delegateGrammar(197)?;
		_la = recog.base.input.la(1);
		while !(_la==ANTLRv4Parser_COMMA) && !(_la==ANTLRv4Parser_SEMI) && recog.err_handler.sync(&mut recog.base, 202)? {
			_la = recog.base.input.la(1);
		}
		while _la==ANTLRv4Parser_COMMA {
			{
			{
			recog.base.match_token(ANTLRv4Parser_COMMA, 198, &mut recog.err_handler)?;
			recog._delegateGrammar(199)?;
			}
			}
			_la = recog.base.input.la(1);
			while !(_la==ANTLRv4Parser_COMMA) && !(_la==ANTLRv4Parser_SEMI) && recog.err_handler.sync(&mut recog.base, 204)? {
				_la = recog.base.input.la(1);
			}
		}
		recog.base.match_token(ANTLRv4Parser_SEMI, 205, &mut recog.err_handler)?;
		}
		})
	}
}
//------------------- delegateGrammar ----------------
pub type DelegateGrammarContextAll<'input, 'arena, Tok = CommonToken<'input>> = DelegateGrammarContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { ANTLRv4ParserNodeKind, DelegateGrammarContext, DelegateGrammarContextExt, RULE_delegateGrammar }

pub trait DelegateGrammarContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    fn identifier_all(&self) -> Vec<&'arena IdentifierContextAll<'input, 'arena, Tok>>;
    fn identifier(&self, i: usize) -> Option<&'arena IdentifierContextAll<'input, 'arena, Tok>>;
    /// Retrieves first TerminalNode corresponding to token ASSIGN
    /// Returns `None` if there is no child corresponding to token ASSIGN
    fn ASSIGN(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> DelegateGrammarContextAttrs<'input, 'arena, Tok> for DelegateGrammarContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    fn identifier_all(&self) -> Vec<&'arena IdentifierContextAll<'input, 'arena, Tok>> {
        self.children_of_type().collect()
    }
    fn identifier(&self, i: usize) -> Option<&'arena IdentifierContextAll<'input, 'arena, Tok>> {
        self.child_of_type(i)
    }
    /// Retrieves first TerminalNode corresponding to token ASSIGN
    /// Returns `None` if there is no child corresponding to token ASSIGN
    fn ASSIGN(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_ASSIGN, 0)
    }
}

impl<'input, 'arena, Input, TF> ANTLRv4Parser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn delegateGrammar(&mut self,) -> Result<&'arena DelegateGrammarContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._delegateGrammar(-1)
	}

	fn _delegateGrammar(&mut self, _invoking_state: i32) -> Result<&'arena DelegateGrammarContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| DelegateGrammarContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena DelegateGrammarContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		match { let _sdp = recog.base.dfa_predict_sync(8, 212, &mut recog.err_handler)?; _sdp } {
			1 =>{
				/*------- Outer Most Alt 1 -------*/
				{
				recog._identifier(207)?;
				recog.base.match_token(ANTLRv4Parser_ASSIGN, 208, &mut recog.err_handler)?;
				recog._identifier(209)?;
				}
			}
		,
			2 =>{
				/*------- Outer Most Alt 2 -------*/
				{
				recog._identifier(211)?;
				}
			}

			_ => {}
		}
		})
	}
}
//------------------- tokensSpec ----------------
pub type TokensSpecContextAll<'input, 'arena, Tok = CommonToken<'input>> = TokensSpecContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { ANTLRv4ParserNodeKind, TokensSpecContext, TokensSpecContextExt, RULE_tokensSpec }

pub trait TokensSpecContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    /// Retrieves first TerminalNode corresponding to token TOKENS
    /// Returns `None` if there is no child corresponding to token TOKENS
    fn TOKENS(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    /// Retrieves first TerminalNode corresponding to token RBRACE
    /// Returns `None` if there is no child corresponding to token RBRACE
    fn RBRACE(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    fn idList(&self) -> Option<&'arena IdListContextAll<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> TokensSpecContextAttrs<'input, 'arena, Tok> for TokensSpecContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    /// Retrieves first TerminalNode corresponding to token TOKENS
    /// Returns `None` if there is no child corresponding to token TOKENS
    fn TOKENS(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_TOKENS, 0)
    }
    /// Retrieves first TerminalNode corresponding to token RBRACE
    /// Returns `None` if there is no child corresponding to token RBRACE
    fn RBRACE(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_RBRACE, 0)
    }
    fn idList(&self) -> Option<&'arena IdListContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
}

impl<'input, 'arena, Input, TF> ANTLRv4Parser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn tokensSpec(&mut self,) -> Result<&'arena TokensSpecContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._tokensSpec(-1)
	}

	fn _tokensSpec(&mut self, _invoking_state: i32) -> Result<&'arena TokensSpecContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| TokensSpecContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena TokensSpecContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		/*------- Outer Most Alt 1 -------*/
		{
		recog.base.match_token(ANTLRv4Parser_TOKENS, 214, &mut recog.err_handler)?;
		_la = recog.base.input.la(1);
		while !(_la==ANTLRv4Parser_TOKEN_REF || _la==ANTLRv4Parser_RULE_REF) && !(_la==ANTLRv4Parser_RBRACE) && recog.err_handler.sync(&mut recog.base, 216)? {
			_la = recog.base.input.la(1);
		}
		if _la==ANTLRv4Parser_TOKEN_REF || _la==ANTLRv4Parser_RULE_REF {
			{
			recog._idList(215)?;
			}
		}

		recog.base.match_token(ANTLRv4Parser_RBRACE, 218, &mut recog.err_handler)?;
		}
		})
	}
}
//------------------- channelsSpec ----------------
pub type ChannelsSpecContextAll<'input, 'arena, Tok = CommonToken<'input>> = ChannelsSpecContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { ANTLRv4ParserNodeKind, ChannelsSpecContext, ChannelsSpecContextExt, RULE_channelsSpec }

pub trait ChannelsSpecContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    /// Retrieves first TerminalNode corresponding to token CHANNELS
    /// Returns `None` if there is no child corresponding to token CHANNELS
    fn CHANNELS(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    /// Retrieves first TerminalNode corresponding to token RBRACE
    /// Returns `None` if there is no child corresponding to token RBRACE
    fn RBRACE(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    fn idList(&self) -> Option<&'arena IdListContextAll<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> ChannelsSpecContextAttrs<'input, 'arena, Tok> for ChannelsSpecContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    /// Retrieves first TerminalNode corresponding to token CHANNELS
    /// Returns `None` if there is no child corresponding to token CHANNELS
    fn CHANNELS(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_CHANNELS, 0)
    }
    /// Retrieves first TerminalNode corresponding to token RBRACE
    /// Returns `None` if there is no child corresponding to token RBRACE
    fn RBRACE(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_RBRACE, 0)
    }
    fn idList(&self) -> Option<&'arena IdListContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
}

impl<'input, 'arena, Input, TF> ANTLRv4Parser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn channelsSpec(&mut self,) -> Result<&'arena ChannelsSpecContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._channelsSpec(-1)
	}

	fn _channelsSpec(&mut self, _invoking_state: i32) -> Result<&'arena ChannelsSpecContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| ChannelsSpecContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena ChannelsSpecContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		/*------- Outer Most Alt 1 -------*/
		{
		recog.base.match_token(ANTLRv4Parser_CHANNELS, 220, &mut recog.err_handler)?;
		_la = recog.base.input.la(1);
		while !(_la==ANTLRv4Parser_TOKEN_REF || _la==ANTLRv4Parser_RULE_REF) && !(_la==ANTLRv4Parser_RBRACE) && recog.err_handler.sync(&mut recog.base, 222)? {
			_la = recog.base.input.la(1);
		}
		if _la==ANTLRv4Parser_TOKEN_REF || _la==ANTLRv4Parser_RULE_REF {
			{
			recog._idList(221)?;
			}
		}

		recog.base.match_token(ANTLRv4Parser_RBRACE, 224, &mut recog.err_handler)?;
		}
		})
	}
}
//------------------- idList ----------------
pub type IdListContextAll<'input, 'arena, Tok = CommonToken<'input>> = IdListContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { ANTLRv4ParserNodeKind, IdListContext, IdListContextExt, RULE_idList }

pub trait IdListContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    fn identifier_all(&self) -> Vec<&'arena IdentifierContextAll<'input, 'arena, Tok>>;
    fn identifier(&self, i: usize) -> Option<&'arena IdentifierContextAll<'input, 'arena, Tok>>;
    /// Retrieves all `TerminalNode`s corresponding to token COMMA in current rule
    fn COMMA_all(&self) -> Vec<&'arena TerminalNode<'input, 'arena, Tok>>;
    /// Retrieves 'i'th TerminalNode corresponding to token COMMA, starting from 0.
    /// Returns `None` if number of children corresponding to token COMMA is less than or equal to `i`.
    fn COMMA(&self, i: usize) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> IdListContextAttrs<'input, 'arena, Tok> for IdListContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    fn identifier_all(&self) -> Vec<&'arena IdentifierContextAll<'input, 'arena, Tok>> {
        self.children_of_type().collect()
    }
    fn identifier(&self, i: usize) -> Option<&'arena IdentifierContextAll<'input, 'arena, Tok>> {
        self.child_of_type(i)
    }
    /// Retrieves all `TerminalNode`s corresponding to token COMMA in current rule
    fn COMMA_all(&self) -> Vec<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.tokens_of_type(ANTLRv4Parser_COMMA).collect()
    }
    /// Retrieves 'i'th TerminalNode corresponding to token COMMA, starting from 0.
    /// Returns `None` if number of children corresponding to token COMMA is less than or equal to `i`.
    fn COMMA(&self, i: usize) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_COMMA, i)
    }
}

impl<'input, 'arena, Input, TF> ANTLRv4Parser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn idList(&mut self,) -> Result<&'arena IdListContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._idList(-1)
	}

	fn _idList(&mut self, _invoking_state: i32) -> Result<&'arena IdListContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| IdListContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena IdListContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
        let mut _alt: i32;
		/*------- Outer Most Alt 1 -------*/
		{
		recog._identifier(226)?;
		_alt = { let _sdp = recog.base.dfa_predict(11, 231)?; _sdp };
		while { _alt!=2 && _alt!=INVALID_ALT } {
			if _alt==1 {
				{
				{
				recog.base.match_token(ANTLRv4Parser_COMMA, 227, &mut recog.err_handler)?;
				recog._identifier(228)?;
				}
				} 
			}
			_alt = { let _sdp = recog.base.dfa_predict(11, 233)?; _sdp };
		}
		_la = recog.base.input.la(1);
		if _la==ANTLRv4Parser_COMMA {
			{
			recog.base.match_token(ANTLRv4Parser_COMMA, 234, &mut recog.err_handler)?;
			}
		}

		}
		})
	}
}
//------------------- action_ ----------------
pub type Action_ContextAll<'input, 'arena, Tok = CommonToken<'input>> = Action_Context<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { ANTLRv4ParserNodeKind, Action_Context, Action_ContextExt, RULE_action_ }

pub trait Action_ContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    /// Retrieves first TerminalNode corresponding to token AT
    /// Returns `None` if there is no child corresponding to token AT
    fn AT(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    fn identifier(&self) -> Option<&'arena IdentifierContextAll<'input, 'arena, Tok>>;
    fn actionBlock(&self) -> Option<&'arena ActionBlockContextAll<'input, 'arena, Tok>>;
    fn actionScopeName(&self) -> Option<&'arena ActionScopeNameContextAll<'input, 'arena, Tok>>;
    /// Retrieves first TerminalNode corresponding to token COLONCOLON
    /// Returns `None` if there is no child corresponding to token COLONCOLON
    fn COLONCOLON(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> Action_ContextAttrs<'input, 'arena, Tok> for Action_Context<'input, 'arena, Tok>
where
    'input: 'arena,
{
    /// Retrieves first TerminalNode corresponding to token AT
    /// Returns `None` if there is no child corresponding to token AT
    fn AT(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_AT, 0)
    }
    fn identifier(&self) -> Option<&'arena IdentifierContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    fn actionBlock(&self) -> Option<&'arena ActionBlockContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    fn actionScopeName(&self) -> Option<&'arena ActionScopeNameContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    /// Retrieves first TerminalNode corresponding to token COLONCOLON
    /// Returns `None` if there is no child corresponding to token COLONCOLON
    fn COLONCOLON(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_COLONCOLON, 0)
    }
}

impl<'input, 'arena, Input, TF> ANTLRv4Parser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn action_(&mut self,) -> Result<&'arena Action_ContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._action_(-1)
	}

	fn _action_(&mut self, _invoking_state: i32) -> Result<&'arena Action_ContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| Action_ContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena Action_Context<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		/*------- Outer Most Alt 1 -------*/
		{
		recog.base.match_token(ANTLRv4Parser_AT, 237, &mut recog.err_handler)?;
		match { let _sdp = recog.base.dfa_predict_sync(13, 241, &mut recog.err_handler)?; _sdp } {
			x if x == 1 =>{
				{
				recog._actionScopeName(238)?;
				recog.base.match_token(ANTLRv4Parser_COLONCOLON, 239, &mut recog.err_handler)?;
				}
			}

			_ => {}
		}
		recog._identifier(243)?;
		recog._actionBlock(244)?;
		}
		})
	}
}
//------------------- actionScopeName ----------------
pub type ActionScopeNameContextAll<'input, 'arena, Tok = CommonToken<'input>> = ActionScopeNameContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { ANTLRv4ParserNodeKind, ActionScopeNameContext, ActionScopeNameContextExt, RULE_actionScopeName }

pub trait ActionScopeNameContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    fn identifier(&self) -> Option<&'arena IdentifierContextAll<'input, 'arena, Tok>>;
    /// Retrieves first TerminalNode corresponding to token LEXER
    /// Returns `None` if there is no child corresponding to token LEXER
    fn LEXER(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    /// Retrieves first TerminalNode corresponding to token PARSER
    /// Returns `None` if there is no child corresponding to token PARSER
    fn PARSER(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> ActionScopeNameContextAttrs<'input, 'arena, Tok> for ActionScopeNameContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    fn identifier(&self) -> Option<&'arena IdentifierContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    /// Retrieves first TerminalNode corresponding to token LEXER
    /// Returns `None` if there is no child corresponding to token LEXER
    fn LEXER(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_LEXER, 0)
    }
    /// Retrieves first TerminalNode corresponding to token PARSER
    /// Returns `None` if there is no child corresponding to token PARSER
    fn PARSER(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_PARSER, 0)
    }
}

impl<'input, 'arena, Input, TF> ANTLRv4Parser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn actionScopeName(&mut self,) -> Result<&'arena ActionScopeNameContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._actionScopeName(-1)
	}

	fn _actionScopeName(&mut self, _invoking_state: i32) -> Result<&'arena ActionScopeNameContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| ActionScopeNameContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena ActionScopeNameContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		loop {
		match recog.base.input.la(1) {
		    ANTLRv4Parser_TOKEN_REF |ANTLRv4Parser_RULE_REF  => {
		        /*------- Outer Most Alt 1 -------*/
		        {
		        recog._identifier(246)?;
		        }}
		    ANTLRv4Parser_LEXER  => {
		        /*------- Outer Most Alt 2 -------*/
		        {
		        recog.base.match_token(ANTLRv4Parser_LEXER, 247, &mut recog.err_handler)?;
		        }}
		    ANTLRv4Parser_PARSER  => {
		        /*------- Outer Most Alt 3 -------*/
		        {
		        recog.base.match_token(ANTLRv4Parser_PARSER, 248, &mut recog.err_handler)?;
		        }}
			_ => {
				recog.base.sync_or_no_alt(249, &mut recog.err_handler)?;
				continue
			}
		}
		break
		}
		})
	}
}
//------------------- actionBlock ----------------
pub type ActionBlockContextAll<'input, 'arena, Tok = CommonToken<'input>> = ActionBlockContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { ANTLRv4ParserNodeKind, ActionBlockContext, ActionBlockContextExt, RULE_actionBlock }

pub trait ActionBlockContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    /// Retrieves first TerminalNode corresponding to token ACTION
    /// Returns `None` if there is no child corresponding to token ACTION
    fn ACTION(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> ActionBlockContextAttrs<'input, 'arena, Tok> for ActionBlockContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    /// Retrieves first TerminalNode corresponding to token ACTION
    /// Returns `None` if there is no child corresponding to token ACTION
    fn ACTION(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_ACTION, 0)
    }
}

impl<'input, 'arena, Input, TF> ANTLRv4Parser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn actionBlock(&mut self,) -> Result<&'arena ActionBlockContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._actionBlock(-1)
	}

	fn _actionBlock(&mut self, _invoking_state: i32) -> Result<&'arena ActionBlockContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| ActionBlockContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena ActionBlockContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		/*------- Outer Most Alt 1 -------*/
		{
		recog.base.match_token(ANTLRv4Parser_ACTION, 251, &mut recog.err_handler)?;
		}
		})
	}
}
//------------------- argActionBlock ----------------
pub type ArgActionBlockContextAll<'input, 'arena, Tok = CommonToken<'input>> = ArgActionBlockContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { ANTLRv4ParserNodeKind, ArgActionBlockContext, ArgActionBlockContextExt, RULE_argActionBlock }

pub trait ArgActionBlockContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    /// Retrieves first TerminalNode corresponding to token BEGIN_ARGUMENT
    /// Returns `None` if there is no child corresponding to token BEGIN_ARGUMENT
    fn BEGIN_ARGUMENT(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    /// Retrieves first TerminalNode corresponding to token END_ARGUMENT
    /// Returns `None` if there is no child corresponding to token END_ARGUMENT
    fn END_ARGUMENT(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    /// Retrieves all `TerminalNode`s corresponding to token ARGUMENT_CONTENT in current rule
    fn ARGUMENT_CONTENT_all(&self) -> Vec<&'arena TerminalNode<'input, 'arena, Tok>>;
    /// Retrieves 'i'th TerminalNode corresponding to token ARGUMENT_CONTENT, starting from 0.
    /// Returns `None` if number of children corresponding to token ARGUMENT_CONTENT is less than or equal to `i`.
    fn ARGUMENT_CONTENT(&self, i: usize) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> ArgActionBlockContextAttrs<'input, 'arena, Tok> for ArgActionBlockContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    /// Retrieves first TerminalNode corresponding to token BEGIN_ARGUMENT
    /// Returns `None` if there is no child corresponding to token BEGIN_ARGUMENT
    fn BEGIN_ARGUMENT(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_BEGIN_ARGUMENT, 0)
    }
    /// Retrieves first TerminalNode corresponding to token END_ARGUMENT
    /// Returns `None` if there is no child corresponding to token END_ARGUMENT
    fn END_ARGUMENT(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_END_ARGUMENT, 0)
    }
    /// Retrieves all `TerminalNode`s corresponding to token ARGUMENT_CONTENT in current rule
    fn ARGUMENT_CONTENT_all(&self) -> Vec<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.tokens_of_type(ANTLRv4Parser_ARGUMENT_CONTENT).collect()
    }
    /// Retrieves 'i'th TerminalNode corresponding to token ARGUMENT_CONTENT, starting from 0.
    /// Returns `None` if number of children corresponding to token ARGUMENT_CONTENT is less than or equal to `i`.
    fn ARGUMENT_CONTENT(&self, i: usize) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_ARGUMENT_CONTENT, i)
    }
}

impl<'input, 'arena, Input, TF> ANTLRv4Parser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn argActionBlock(&mut self,) -> Result<&'arena ArgActionBlockContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._argActionBlock(-1)
	}

	fn _argActionBlock(&mut self, _invoking_state: i32) -> Result<&'arena ArgActionBlockContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| ArgActionBlockContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena ArgActionBlockContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
        let mut _alt: i32;
		/*------- Outer Most Alt 1 -------*/
		{
		recog.base.match_token(ANTLRv4Parser_BEGIN_ARGUMENT, 253, &mut recog.err_handler)?;
		_alt = recog.base.adaptive_predict_sync(15, 257, &mut recog.err_handler)?;
		while { _alt!=1 && _alt!=INVALID_ALT } {
			if _alt==1+1 {
				{
				{
				recog.base.match_token(ANTLRv4Parser_ARGUMENT_CONTENT, 254, &mut recog.err_handler)?;
				}
				} 
			}
			_alt = recog.base.adaptive_predict_sync(15, 259, &mut recog.err_handler)?;
		}
		recog.base.match_token(ANTLRv4Parser_END_ARGUMENT, 260, &mut recog.err_handler)?;
		}
		})
	}
}
//------------------- modeSpec ----------------
pub type ModeSpecContextAll<'input, 'arena, Tok = CommonToken<'input>> = ModeSpecContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { ANTLRv4ParserNodeKind, ModeSpecContext, ModeSpecContextExt, RULE_modeSpec }

pub trait ModeSpecContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    /// Retrieves first TerminalNode corresponding to token MODE
    /// Returns `None` if there is no child corresponding to token MODE
    fn MODE(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    fn identifier(&self) -> Option<&'arena IdentifierContextAll<'input, 'arena, Tok>>;
    /// Retrieves first TerminalNode corresponding to token SEMI
    /// Returns `None` if there is no child corresponding to token SEMI
    fn SEMI(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    fn lexerRuleSpec_all(&self) -> Vec<&'arena LexerRuleSpecContextAll<'input, 'arena, Tok>>;
    fn lexerRuleSpec(&self, i: usize) -> Option<&'arena LexerRuleSpecContextAll<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> ModeSpecContextAttrs<'input, 'arena, Tok> for ModeSpecContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    /// Retrieves first TerminalNode corresponding to token MODE
    /// Returns `None` if there is no child corresponding to token MODE
    fn MODE(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_MODE, 0)
    }
    fn identifier(&self) -> Option<&'arena IdentifierContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    /// Retrieves first TerminalNode corresponding to token SEMI
    /// Returns `None` if there is no child corresponding to token SEMI
    fn SEMI(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_SEMI, 0)
    }
    fn lexerRuleSpec_all(&self) -> Vec<&'arena LexerRuleSpecContextAll<'input, 'arena, Tok>> {
        self.children_of_type().collect()
    }
    fn lexerRuleSpec(&self, i: usize) -> Option<&'arena LexerRuleSpecContextAll<'input, 'arena, Tok>> {
        self.child_of_type(i)
    }
}

impl<'input, 'arena, Input, TF> ANTLRv4Parser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn modeSpec(&mut self,) -> Result<&'arena ModeSpecContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._modeSpec(-1)
	}

	fn _modeSpec(&mut self, _invoking_state: i32) -> Result<&'arena ModeSpecContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| ModeSpecContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena ModeSpecContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		/*------- Outer Most Alt 1 -------*/
		{
		recog.base.match_token(ANTLRv4Parser_MODE, 262, &mut recog.err_handler)?;
		recog._identifier(263)?;
		recog.base.match_token(ANTLRv4Parser_SEMI, 264, &mut recog.err_handler)?;
		_la = recog.base.input.la(1);
		while _la==ANTLRv4Parser_TOKEN_REF || _la==ANTLRv4Parser_FRAGMENT {
			{
			{
			recog._lexerRuleSpec(265)?;
			}
			}
			_la = recog.base.input.la(1);
		}
		}
		})
	}
}
//------------------- rules ----------------
pub type RulesContextAll<'input, 'arena, Tok = CommonToken<'input>> = RulesContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { ANTLRv4ParserNodeKind, RulesContext, RulesContextExt, RULE_rules }

pub trait RulesContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    fn ruleSpec_all(&self) -> Vec<&'arena RuleSpecContextAll<'input, 'arena, Tok>>;
    fn ruleSpec(&self, i: usize) -> Option<&'arena RuleSpecContextAll<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> RulesContextAttrs<'input, 'arena, Tok> for RulesContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    fn ruleSpec_all(&self) -> Vec<&'arena RuleSpecContextAll<'input, 'arena, Tok>> {
        self.children_of_type().collect()
    }
    fn ruleSpec(&self, i: usize) -> Option<&'arena RuleSpecContextAll<'input, 'arena, Tok>> {
        self.child_of_type(i)
    }
}

impl<'input, 'arena, Input, TF> ANTLRv4Parser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn rules(&mut self,) -> Result<&'arena RulesContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._rules(-1)
	}

	fn _rules(&mut self, _invoking_state: i32) -> Result<&'arena RulesContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::check_thread_stack!(self._rules(_invoking_state));
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| RulesContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena RulesContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		/*------- Outer Most Alt 1 -------*/
		{
		_la = recog.base.input.la(1);
		while (((_la) & !0x3f) == 0 && ((1u64 << _la) & 7405574) != 0) {
			{
			{
			recog._ruleSpec(271)?;
			}
			}
			_la = recog.base.input.la(1);
		}
		}
		})
	}
}
//------------------- ruleSpec ----------------
pub type RuleSpecContextAll<'input, 'arena, Tok = CommonToken<'input>> = RuleSpecContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { ANTLRv4ParserNodeKind, RuleSpecContext, RuleSpecContextExt, RULE_ruleSpec }

pub trait RuleSpecContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    fn parserRuleSpec(&self) -> Option<&'arena ParserRuleSpecContextAll<'input, 'arena, Tok>>;
    fn lexerRuleSpec(&self) -> Option<&'arena LexerRuleSpecContextAll<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> RuleSpecContextAttrs<'input, 'arena, Tok> for RuleSpecContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    fn parserRuleSpec(&self) -> Option<&'arena ParserRuleSpecContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    fn lexerRuleSpec(&self) -> Option<&'arena LexerRuleSpecContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
}

impl<'input, 'arena, Input, TF> ANTLRv4Parser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn ruleSpec(&mut self,) -> Result<&'arena RuleSpecContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._ruleSpec(-1)
	}

	fn _ruleSpec(&mut self, _invoking_state: i32) -> Result<&'arena RuleSpecContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| RuleSpecContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena RuleSpecContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		match { let _sdp = recog.base.dfa_predict_sync(18, 279, &mut recog.err_handler)?; _sdp } {
			1 =>{
				/*------- Outer Most Alt 1 -------*/
				{
				recog._parserRuleSpec(277)?;
				}
			}
		,
			2 =>{
				/*------- Outer Most Alt 2 -------*/
				{
				recog._lexerRuleSpec(278)?;
				}
			}

			_ => {}
		}
		})
	}
}
//------------------- parserRuleSpec ----------------
pub type ParserRuleSpecContextAll<'input, 'arena, Tok = CommonToken<'input>> = ParserRuleSpecContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { ANTLRv4ParserNodeKind, ParserRuleSpecContext, ParserRuleSpecContextExt, RULE_parserRuleSpec }

pub trait ParserRuleSpecContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    /// Retrieves first TerminalNode corresponding to token RULE_REF
    /// Returns `None` if there is no child corresponding to token RULE_REF
    fn RULE_REF(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    /// Retrieves first TerminalNode corresponding to token COLON
    /// Returns `None` if there is no child corresponding to token COLON
    fn COLON(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    fn ruleBlock(&self) -> Option<&'arena RuleBlockContextAll<'input, 'arena, Tok>>;
    /// Retrieves first TerminalNode corresponding to token SEMI
    /// Returns `None` if there is no child corresponding to token SEMI
    fn SEMI(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    fn exceptionGroup(&self) -> Option<&'arena ExceptionGroupContextAll<'input, 'arena, Tok>>;
    fn ruleModifiers(&self) -> Option<&'arena RuleModifiersContextAll<'input, 'arena, Tok>>;
    fn argActionBlock(&self) -> Option<&'arena ArgActionBlockContextAll<'input, 'arena, Tok>>;
    fn ruleReturns(&self) -> Option<&'arena RuleReturnsContextAll<'input, 'arena, Tok>>;
    fn throwsSpec(&self) -> Option<&'arena ThrowsSpecContextAll<'input, 'arena, Tok>>;
    fn localsSpec(&self) -> Option<&'arena LocalsSpecContextAll<'input, 'arena, Tok>>;
    fn rulePrequel_all(&self) -> Vec<&'arena RulePrequelContextAll<'input, 'arena, Tok>>;
    fn rulePrequel(&self, i: usize) -> Option<&'arena RulePrequelContextAll<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> ParserRuleSpecContextAttrs<'input, 'arena, Tok> for ParserRuleSpecContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    /// Retrieves first TerminalNode corresponding to token RULE_REF
    /// Returns `None` if there is no child corresponding to token RULE_REF
    fn RULE_REF(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_RULE_REF, 0)
    }
    /// Retrieves first TerminalNode corresponding to token COLON
    /// Returns `None` if there is no child corresponding to token COLON
    fn COLON(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_COLON, 0)
    }
    fn ruleBlock(&self) -> Option<&'arena RuleBlockContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    /// Retrieves first TerminalNode corresponding to token SEMI
    /// Returns `None` if there is no child corresponding to token SEMI
    fn SEMI(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_SEMI, 0)
    }
    fn exceptionGroup(&self) -> Option<&'arena ExceptionGroupContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    fn ruleModifiers(&self) -> Option<&'arena RuleModifiersContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    fn argActionBlock(&self) -> Option<&'arena ArgActionBlockContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    fn ruleReturns(&self) -> Option<&'arena RuleReturnsContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    fn throwsSpec(&self) -> Option<&'arena ThrowsSpecContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    fn localsSpec(&self) -> Option<&'arena LocalsSpecContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    fn rulePrequel_all(&self) -> Vec<&'arena RulePrequelContextAll<'input, 'arena, Tok>> {
        self.children_of_type().collect()
    }
    fn rulePrequel(&self, i: usize) -> Option<&'arena RulePrequelContextAll<'input, 'arena, Tok>> {
        self.child_of_type(i)
    }
}

impl<'input, 'arena, Input, TF> ANTLRv4Parser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn parserRuleSpec(&mut self,) -> Result<&'arena ParserRuleSpecContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._parserRuleSpec(-1)
	}

	fn _parserRuleSpec(&mut self, _invoking_state: i32) -> Result<&'arena ParserRuleSpecContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::check_thread_stack!(self._parserRuleSpec(_invoking_state));
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| ParserRuleSpecContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena ParserRuleSpecContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		/*------- Outer Most Alt 1 -------*/
		{
		_la = recog.base.input.la(1);
		while !((((_la) & !0x3f) == 0 && ((1u64 << _la) & 7405568) != 0)) && !(_la==ANTLRv4Parser_RULE_REF) && recog.err_handler.sync(&mut recog.base, 282)? {
			_la = recog.base.input.la(1);
		}
		if (((_la) & !0x3f) == 0 && ((1u64 << _la) & 7405568) != 0) {
			{
			recog._ruleModifiers(281)?;
			}
		}

		recog.base.match_token(ANTLRv4Parser_RULE_REF, 284, &mut recog.err_handler)?;
		_la = recog.base.input.la(1);
		while !(_la==ANTLRv4Parser_BEGIN_ARGUMENT) && !((((_la) & !0x3f) == 0 && ((1u64 << _la) & 595595264) != 0) || _la==ANTLRv4Parser_AT) && recog.err_handler.sync(&mut recog.base, 286)? {
			_la = recog.base.input.la(1);
		}
		if _la==ANTLRv4Parser_BEGIN_ARGUMENT {
			{
			recog._argActionBlock(285)?;
			}
		}

		_la = recog.base.input.la(1);
		while !(_la==ANTLRv4Parser_RETURNS) && !((((_la) & !0x3f) == 0 && ((1u64 << _la) & 587206656) != 0) || _la==ANTLRv4Parser_AT) && recog.err_handler.sync(&mut recog.base, 289)? {
			_la = recog.base.input.la(1);
		}
		if _la==ANTLRv4Parser_RETURNS {
			{
			recog._ruleReturns(288)?;
			}
		}

		_la = recog.base.input.la(1);
		while !(_la==ANTLRv4Parser_THROWS) && !((((_la) & !0x3f) == 0 && ((1u64 << _la) & 553652224) != 0) || _la==ANTLRv4Parser_AT) && recog.err_handler.sync(&mut recog.base, 292)? {
			_la = recog.base.input.la(1);
		}
		if _la==ANTLRv4Parser_THROWS {
			{
			recog._throwsSpec(291)?;
			}
		}

		_la = recog.base.input.la(1);
		while !(_la==ANTLRv4Parser_LOCALS) && !(_la==ANTLRv4Parser_OPTIONS || _la==ANTLRv4Parser_COLON || _la==ANTLRv4Parser_AT) && recog.err_handler.sync(&mut recog.base, 295)? {
			_la = recog.base.input.la(1);
		}
		if _la==ANTLRv4Parser_LOCALS {
			{
			recog._localsSpec(294)?;
			}
		}

		_la = recog.base.input.la(1);
		while !(_la==ANTLRv4Parser_OPTIONS || _la==ANTLRv4Parser_AT) && !(_la==ANTLRv4Parser_COLON) && recog.err_handler.sync(&mut recog.base, 300)? {
			_la = recog.base.input.la(1);
		}
		while _la==ANTLRv4Parser_OPTIONS || _la==ANTLRv4Parser_AT {
			{
			{
			recog._rulePrequel(297)?;
			}
			}
			_la = recog.base.input.la(1);
			while !(_la==ANTLRv4Parser_OPTIONS || _la==ANTLRv4Parser_AT) && !(_la==ANTLRv4Parser_COLON) && recog.err_handler.sync(&mut recog.base, 302)? {
				_la = recog.base.input.la(1);
			}
		}
		recog.base.match_token(ANTLRv4Parser_COLON, 303, &mut recog.err_handler)?;
		recog._ruleBlock(304)?;
		recog.base.match_token(ANTLRv4Parser_SEMI, 305, &mut recog.err_handler)?;
		recog._exceptionGroup(306)?;
		}
		})
	}
}
//------------------- exceptionGroup ----------------
pub type ExceptionGroupContextAll<'input, 'arena, Tok = CommonToken<'input>> = ExceptionGroupContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { ANTLRv4ParserNodeKind, ExceptionGroupContext, ExceptionGroupContextExt, RULE_exceptionGroup }

pub trait ExceptionGroupContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    fn exceptionHandler_all(&self) -> Vec<&'arena ExceptionHandlerContextAll<'input, 'arena, Tok>>;
    fn exceptionHandler(&self, i: usize) -> Option<&'arena ExceptionHandlerContextAll<'input, 'arena, Tok>>;
    fn finallyClause(&self) -> Option<&'arena FinallyClauseContextAll<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> ExceptionGroupContextAttrs<'input, 'arena, Tok> for ExceptionGroupContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    fn exceptionHandler_all(&self) -> Vec<&'arena ExceptionHandlerContextAll<'input, 'arena, Tok>> {
        self.children_of_type().collect()
    }
    fn exceptionHandler(&self, i: usize) -> Option<&'arena ExceptionHandlerContextAll<'input, 'arena, Tok>> {
        self.child_of_type(i)
    }
    fn finallyClause(&self) -> Option<&'arena FinallyClauseContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
}

impl<'input, 'arena, Input, TF> ANTLRv4Parser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn exceptionGroup(&mut self,) -> Result<&'arena ExceptionGroupContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._exceptionGroup(-1)
	}

	fn _exceptionGroup(&mut self, _invoking_state: i32) -> Result<&'arena ExceptionGroupContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| ExceptionGroupContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena ExceptionGroupContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		/*------- Outer Most Alt 1 -------*/
		{
		_la = recog.base.input.la(1);
		while _la==ANTLRv4Parser_CATCH {
			{
			{
			recog._exceptionHandler(308)?;
			}
			}
			_la = recog.base.input.la(1);
		}
		_la = recog.base.input.la(1);
		if _la==ANTLRv4Parser_FINALLY {
			{
			recog._finallyClause(314)?;
			}
		}

		}
		})
	}
}
//------------------- exceptionHandler ----------------
pub type ExceptionHandlerContextAll<'input, 'arena, Tok = CommonToken<'input>> = ExceptionHandlerContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { ANTLRv4ParserNodeKind, ExceptionHandlerContext, ExceptionHandlerContextExt, RULE_exceptionHandler }

pub trait ExceptionHandlerContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    /// Retrieves first TerminalNode corresponding to token CATCH
    /// Returns `None` if there is no child corresponding to token CATCH
    fn CATCH(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    fn argActionBlock(&self) -> Option<&'arena ArgActionBlockContextAll<'input, 'arena, Tok>>;
    fn actionBlock(&self) -> Option<&'arena ActionBlockContextAll<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> ExceptionHandlerContextAttrs<'input, 'arena, Tok> for ExceptionHandlerContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    /// Retrieves first TerminalNode corresponding to token CATCH
    /// Returns `None` if there is no child corresponding to token CATCH
    fn CATCH(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_CATCH, 0)
    }
    fn argActionBlock(&self) -> Option<&'arena ArgActionBlockContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    fn actionBlock(&self) -> Option<&'arena ActionBlockContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
}

impl<'input, 'arena, Input, TF> ANTLRv4Parser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn exceptionHandler(&mut self,) -> Result<&'arena ExceptionHandlerContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._exceptionHandler(-1)
	}

	fn _exceptionHandler(&mut self, _invoking_state: i32) -> Result<&'arena ExceptionHandlerContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| ExceptionHandlerContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena ExceptionHandlerContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		/*------- Outer Most Alt 1 -------*/
		{
		recog.base.match_token(ANTLRv4Parser_CATCH, 317, &mut recog.err_handler)?;
		recog._argActionBlock(318)?;
		recog._actionBlock(319)?;
		}
		})
	}
}
//------------------- finallyClause ----------------
pub type FinallyClauseContextAll<'input, 'arena, Tok = CommonToken<'input>> = FinallyClauseContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { ANTLRv4ParserNodeKind, FinallyClauseContext, FinallyClauseContextExt, RULE_finallyClause }

pub trait FinallyClauseContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    /// Retrieves first TerminalNode corresponding to token FINALLY
    /// Returns `None` if there is no child corresponding to token FINALLY
    fn FINALLY(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    fn actionBlock(&self) -> Option<&'arena ActionBlockContextAll<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> FinallyClauseContextAttrs<'input, 'arena, Tok> for FinallyClauseContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    /// Retrieves first TerminalNode corresponding to token FINALLY
    /// Returns `None` if there is no child corresponding to token FINALLY
    fn FINALLY(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_FINALLY, 0)
    }
    fn actionBlock(&self) -> Option<&'arena ActionBlockContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
}

impl<'input, 'arena, Input, TF> ANTLRv4Parser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn finallyClause(&mut self,) -> Result<&'arena FinallyClauseContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._finallyClause(-1)
	}

	fn _finallyClause(&mut self, _invoking_state: i32) -> Result<&'arena FinallyClauseContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| FinallyClauseContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena FinallyClauseContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		/*------- Outer Most Alt 1 -------*/
		{
		recog.base.match_token(ANTLRv4Parser_FINALLY, 321, &mut recog.err_handler)?;
		recog._actionBlock(322)?;
		}
		})
	}
}
//------------------- rulePrequel ----------------
pub type RulePrequelContextAll<'input, 'arena, Tok = CommonToken<'input>> = RulePrequelContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { ANTLRv4ParserNodeKind, RulePrequelContext, RulePrequelContextExt, RULE_rulePrequel }

pub trait RulePrequelContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    fn optionsSpec(&self) -> Option<&'arena OptionsSpecContextAll<'input, 'arena, Tok>>;
    fn ruleAction(&self) -> Option<&'arena RuleActionContextAll<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> RulePrequelContextAttrs<'input, 'arena, Tok> for RulePrequelContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    fn optionsSpec(&self) -> Option<&'arena OptionsSpecContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    fn ruleAction(&self) -> Option<&'arena RuleActionContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
}

impl<'input, 'arena, Input, TF> ANTLRv4Parser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn rulePrequel(&mut self,) -> Result<&'arena RulePrequelContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._rulePrequel(-1)
	}

	fn _rulePrequel(&mut self, _invoking_state: i32) -> Result<&'arena RulePrequelContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| RulePrequelContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena RulePrequelContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		loop {
		match recog.base.input.la(1) {
		    ANTLRv4Parser_OPTIONS  => {
		        /*------- Outer Most Alt 1 -------*/
		        {
		        recog._optionsSpec(324)?;
		        }}
		    ANTLRv4Parser_AT  => {
		        /*------- Outer Most Alt 2 -------*/
		        {
		        recog._ruleAction(325)?;
		        }}
			_ => {
				recog.base.sync_or_no_alt(326, &mut recog.err_handler)?;
				continue
			}
		}
		break
		}
		})
	}
}
//------------------- ruleReturns ----------------
pub type RuleReturnsContextAll<'input, 'arena, Tok = CommonToken<'input>> = RuleReturnsContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { ANTLRv4ParserNodeKind, RuleReturnsContext, RuleReturnsContextExt, RULE_ruleReturns }

pub trait RuleReturnsContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    /// Retrieves first TerminalNode corresponding to token RETURNS
    /// Returns `None` if there is no child corresponding to token RETURNS
    fn RETURNS(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    fn argActionBlock(&self) -> Option<&'arena ArgActionBlockContextAll<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> RuleReturnsContextAttrs<'input, 'arena, Tok> for RuleReturnsContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    /// Retrieves first TerminalNode corresponding to token RETURNS
    /// Returns `None` if there is no child corresponding to token RETURNS
    fn RETURNS(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_RETURNS, 0)
    }
    fn argActionBlock(&self) -> Option<&'arena ArgActionBlockContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
}

impl<'input, 'arena, Input, TF> ANTLRv4Parser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn ruleReturns(&mut self,) -> Result<&'arena RuleReturnsContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._ruleReturns(-1)
	}

	fn _ruleReturns(&mut self, _invoking_state: i32) -> Result<&'arena RuleReturnsContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| RuleReturnsContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena RuleReturnsContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		/*------- Outer Most Alt 1 -------*/
		{
		recog.base.match_token(ANTLRv4Parser_RETURNS, 328, &mut recog.err_handler)?;
		recog._argActionBlock(329)?;
		}
		})
	}
}
//------------------- throwsSpec ----------------
pub type ThrowsSpecContextAll<'input, 'arena, Tok = CommonToken<'input>> = ThrowsSpecContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { ANTLRv4ParserNodeKind, ThrowsSpecContext, ThrowsSpecContextExt, RULE_throwsSpec }

pub trait ThrowsSpecContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    /// Retrieves first TerminalNode corresponding to token THROWS
    /// Returns `None` if there is no child corresponding to token THROWS
    fn THROWS(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    fn qualifiedIdentifier_all(&self) -> Vec<&'arena QualifiedIdentifierContextAll<'input, 'arena, Tok>>;
    fn qualifiedIdentifier(&self, i: usize) -> Option<&'arena QualifiedIdentifierContextAll<'input, 'arena, Tok>>;
    /// Retrieves all `TerminalNode`s corresponding to token COMMA in current rule
    fn COMMA_all(&self) -> Vec<&'arena TerminalNode<'input, 'arena, Tok>>;
    /// Retrieves 'i'th TerminalNode corresponding to token COMMA, starting from 0.
    /// Returns `None` if number of children corresponding to token COMMA is less than or equal to `i`.
    fn COMMA(&self, i: usize) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> ThrowsSpecContextAttrs<'input, 'arena, Tok> for ThrowsSpecContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    /// Retrieves first TerminalNode corresponding to token THROWS
    /// Returns `None` if there is no child corresponding to token THROWS
    fn THROWS(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_THROWS, 0)
    }
    fn qualifiedIdentifier_all(&self) -> Vec<&'arena QualifiedIdentifierContextAll<'input, 'arena, Tok>> {
        self.children_of_type().collect()
    }
    fn qualifiedIdentifier(&self, i: usize) -> Option<&'arena QualifiedIdentifierContextAll<'input, 'arena, Tok>> {
        self.child_of_type(i)
    }
    /// Retrieves all `TerminalNode`s corresponding to token COMMA in current rule
    fn COMMA_all(&self) -> Vec<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.tokens_of_type(ANTLRv4Parser_COMMA).collect()
    }
    /// Retrieves 'i'th TerminalNode corresponding to token COMMA, starting from 0.
    /// Returns `None` if number of children corresponding to token COMMA is less than or equal to `i`.
    fn COMMA(&self, i: usize) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_COMMA, i)
    }
}

impl<'input, 'arena, Input, TF> ANTLRv4Parser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn throwsSpec(&mut self,) -> Result<&'arena ThrowsSpecContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._throwsSpec(-1)
	}

	fn _throwsSpec(&mut self, _invoking_state: i32) -> Result<&'arena ThrowsSpecContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| ThrowsSpecContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena ThrowsSpecContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		/*------- Outer Most Alt 1 -------*/
		{
		recog.base.match_token(ANTLRv4Parser_THROWS, 331, &mut recog.err_handler)?;
		recog._qualifiedIdentifier(332)?;
		_la = recog.base.input.la(1);
		while _la==ANTLRv4Parser_COMMA {
			{
			{
			recog.base.match_token(ANTLRv4Parser_COMMA, 333, &mut recog.err_handler)?;
			recog._qualifiedIdentifier(334)?;
			}
			}
			_la = recog.base.input.la(1);
		}
		}
		})
	}
}
//------------------- localsSpec ----------------
pub type LocalsSpecContextAll<'input, 'arena, Tok = CommonToken<'input>> = LocalsSpecContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { ANTLRv4ParserNodeKind, LocalsSpecContext, LocalsSpecContextExt, RULE_localsSpec }

pub trait LocalsSpecContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    /// Retrieves first TerminalNode corresponding to token LOCALS
    /// Returns `None` if there is no child corresponding to token LOCALS
    fn LOCALS(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    fn argActionBlock(&self) -> Option<&'arena ArgActionBlockContextAll<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> LocalsSpecContextAttrs<'input, 'arena, Tok> for LocalsSpecContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    /// Retrieves first TerminalNode corresponding to token LOCALS
    /// Returns `None` if there is no child corresponding to token LOCALS
    fn LOCALS(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_LOCALS, 0)
    }
    fn argActionBlock(&self) -> Option<&'arena ArgActionBlockContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
}

impl<'input, 'arena, Input, TF> ANTLRv4Parser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn localsSpec(&mut self,) -> Result<&'arena LocalsSpecContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._localsSpec(-1)
	}

	fn _localsSpec(&mut self, _invoking_state: i32) -> Result<&'arena LocalsSpecContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| LocalsSpecContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena LocalsSpecContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		/*------- Outer Most Alt 1 -------*/
		{
		recog.base.match_token(ANTLRv4Parser_LOCALS, 340, &mut recog.err_handler)?;
		recog._argActionBlock(341)?;
		}
		})
	}
}
//------------------- ruleAction ----------------
pub type RuleActionContextAll<'input, 'arena, Tok = CommonToken<'input>> = RuleActionContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { ANTLRv4ParserNodeKind, RuleActionContext, RuleActionContextExt, RULE_ruleAction }

pub trait RuleActionContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    /// Retrieves first TerminalNode corresponding to token AT
    /// Returns `None` if there is no child corresponding to token AT
    fn AT(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    fn identifier(&self) -> Option<&'arena IdentifierContextAll<'input, 'arena, Tok>>;
    fn actionBlock(&self) -> Option<&'arena ActionBlockContextAll<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> RuleActionContextAttrs<'input, 'arena, Tok> for RuleActionContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    /// Retrieves first TerminalNode corresponding to token AT
    /// Returns `None` if there is no child corresponding to token AT
    fn AT(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_AT, 0)
    }
    fn identifier(&self) -> Option<&'arena IdentifierContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    fn actionBlock(&self) -> Option<&'arena ActionBlockContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
}

impl<'input, 'arena, Input, TF> ANTLRv4Parser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn ruleAction(&mut self,) -> Result<&'arena RuleActionContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._ruleAction(-1)
	}

	fn _ruleAction(&mut self, _invoking_state: i32) -> Result<&'arena RuleActionContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| RuleActionContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena RuleActionContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		/*------- Outer Most Alt 1 -------*/
		{
		recog.base.match_token(ANTLRv4Parser_AT, 343, &mut recog.err_handler)?;
		recog._identifier(344)?;
		recog._actionBlock(345)?;
		}
		})
	}
}
//------------------- ruleModifiers ----------------
pub type RuleModifiersContextAll<'input, 'arena, Tok = CommonToken<'input>> = RuleModifiersContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { ANTLRv4ParserNodeKind, RuleModifiersContext, RuleModifiersContextExt, RULE_ruleModifiers }

pub trait RuleModifiersContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    fn ruleModifier_all(&self) -> Vec<&'arena RuleModifierContextAll<'input, 'arena, Tok>>;
    fn ruleModifier(&self, i: usize) -> Option<&'arena RuleModifierContextAll<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> RuleModifiersContextAttrs<'input, 'arena, Tok> for RuleModifiersContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    fn ruleModifier_all(&self) -> Vec<&'arena RuleModifierContextAll<'input, 'arena, Tok>> {
        self.children_of_type().collect()
    }
    fn ruleModifier(&self, i: usize) -> Option<&'arena RuleModifierContextAll<'input, 'arena, Tok>> {
        self.child_of_type(i)
    }
}

impl<'input, 'arena, Input, TF> ANTLRv4Parser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn ruleModifiers(&mut self,) -> Result<&'arena RuleModifiersContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._ruleModifiers(-1)
	}

	fn _ruleModifiers(&mut self, _invoking_state: i32) -> Result<&'arena RuleModifiersContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| RuleModifiersContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena RuleModifiersContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		/*------- Outer Most Alt 1 -------*/
		{
		_la = recog.base.input.la(1);
		while !((((_la) & !0x3f) == 0 && ((1u64 << _la) & 7405568) != 0)) && recog.err_handler.sync(&mut recog.base, 348)? {
			_la = recog.base.input.la(1);
		}
		loop {
			{
			{
			recog._ruleModifier(347)?;
			}
			}
			_la = recog.base.input.la(1);
			if !((((_la) & !0x3f) == 0 && ((1u64 << _la) & 7405568) != 0)) {break}
		}
		}
		})
	}
}
//------------------- ruleModifier ----------------
pub type RuleModifierContextAll<'input, 'arena, Tok = CommonToken<'input>> = RuleModifierContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { ANTLRv4ParserNodeKind, RuleModifierContext, RuleModifierContextExt, RULE_ruleModifier }

pub trait RuleModifierContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    /// Retrieves first TerminalNode corresponding to token PUBLIC
    /// Returns `None` if there is no child corresponding to token PUBLIC
    fn PUBLIC(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    /// Retrieves first TerminalNode corresponding to token PRIVATE
    /// Returns `None` if there is no child corresponding to token PRIVATE
    fn PRIVATE(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    /// Retrieves first TerminalNode corresponding to token PROTECTED
    /// Returns `None` if there is no child corresponding to token PROTECTED
    fn PROTECTED(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    /// Retrieves first TerminalNode corresponding to token FRAGMENT
    /// Returns `None` if there is no child corresponding to token FRAGMENT
    fn FRAGMENT(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> RuleModifierContextAttrs<'input, 'arena, Tok> for RuleModifierContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    /// Retrieves first TerminalNode corresponding to token PUBLIC
    /// Returns `None` if there is no child corresponding to token PUBLIC
    fn PUBLIC(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_PUBLIC, 0)
    }
    /// Retrieves first TerminalNode corresponding to token PRIVATE
    /// Returns `None` if there is no child corresponding to token PRIVATE
    fn PRIVATE(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_PRIVATE, 0)
    }
    /// Retrieves first TerminalNode corresponding to token PROTECTED
    /// Returns `None` if there is no child corresponding to token PROTECTED
    fn PROTECTED(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_PROTECTED, 0)
    }
    /// Retrieves first TerminalNode corresponding to token FRAGMENT
    /// Returns `None` if there is no child corresponding to token FRAGMENT
    fn FRAGMENT(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_FRAGMENT, 0)
    }
}

impl<'input, 'arena, Input, TF> ANTLRv4Parser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn ruleModifier(&mut self,) -> Result<&'arena RuleModifierContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._ruleModifier(-1)
	}

	fn _ruleModifier(&mut self, _invoking_state: i32) -> Result<&'arena RuleModifierContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| RuleModifierContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena RuleModifierContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		/*------- Outer Most Alt 1 -------*/
		{
		_la = recog.base.input.la(1);
		if { !((((_la) & !0x3f) == 0 && ((1u64 << _la) & 7405568) != 0)) } {
			recog.err_handler.recover_inline(&mut recog.base, 352)?;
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
//------------------- ruleBlock ----------------
pub type RuleBlockContextAll<'input, 'arena, Tok = CommonToken<'input>> = RuleBlockContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { ANTLRv4ParserNodeKind, RuleBlockContext, RuleBlockContextExt, RULE_ruleBlock }

pub trait RuleBlockContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    fn ruleAltList(&self) -> Option<&'arena RuleAltListContextAll<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> RuleBlockContextAttrs<'input, 'arena, Tok> for RuleBlockContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    fn ruleAltList(&self) -> Option<&'arena RuleAltListContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
}

impl<'input, 'arena, Input, TF> ANTLRv4Parser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn ruleBlock(&mut self,) -> Result<&'arena RuleBlockContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._ruleBlock(-1)
	}

	fn _ruleBlock(&mut self, _invoking_state: i32) -> Result<&'arena RuleBlockContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::check_thread_stack!(self._ruleBlock(_invoking_state));
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| RuleBlockContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena RuleBlockContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		/*------- Outer Most Alt 1 -------*/
		{
		recog._ruleAltList(354)?;
		}
		})
	}
}
//------------------- ruleAltList ----------------
pub type RuleAltListContextAll<'input, 'arena, Tok = CommonToken<'input>> = RuleAltListContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { ANTLRv4ParserNodeKind, RuleAltListContext, RuleAltListContextExt, RULE_ruleAltList }

pub trait RuleAltListContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    fn labeledAlt_all(&self) -> Vec<&'arena LabeledAltContextAll<'input, 'arena, Tok>>;
    fn labeledAlt(&self, i: usize) -> Option<&'arena LabeledAltContextAll<'input, 'arena, Tok>>;
    /// Retrieves all `TerminalNode`s corresponding to token OR in current rule
    fn OR_all(&self) -> Vec<&'arena TerminalNode<'input, 'arena, Tok>>;
    /// Retrieves 'i'th TerminalNode corresponding to token OR, starting from 0.
    /// Returns `None` if number of children corresponding to token OR is less than or equal to `i`.
    fn OR(&self, i: usize) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> RuleAltListContextAttrs<'input, 'arena, Tok> for RuleAltListContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    fn labeledAlt_all(&self) -> Vec<&'arena LabeledAltContextAll<'input, 'arena, Tok>> {
        self.children_of_type().collect()
    }
    fn labeledAlt(&self, i: usize) -> Option<&'arena LabeledAltContextAll<'input, 'arena, Tok>> {
        self.child_of_type(i)
    }
    /// Retrieves all `TerminalNode`s corresponding to token OR in current rule
    fn OR_all(&self) -> Vec<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.tokens_of_type(ANTLRv4Parser_OR).collect()
    }
    /// Retrieves 'i'th TerminalNode corresponding to token OR, starting from 0.
    /// Returns `None` if number of children corresponding to token OR is less than or equal to `i`.
    fn OR(&self, i: usize) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_OR, i)
    }
}

impl<'input, 'arena, Input, TF> ANTLRv4Parser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn ruleAltList(&mut self,) -> Result<&'arena RuleAltListContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._ruleAltList(-1)
	}

	fn _ruleAltList(&mut self, _invoking_state: i32) -> Result<&'arena RuleAltListContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| RuleAltListContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena RuleAltListContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		/*------- Outer Most Alt 1 -------*/
		{
		recog._labeledAlt(356)?;
		_la = recog.base.input.la(1);
		while _la==ANTLRv4Parser_OR {
			{
			{
			recog.base.match_token(ANTLRv4Parser_OR, 357, &mut recog.err_handler)?;
			recog._labeledAlt(358)?;
			}
			}
			_la = recog.base.input.la(1);
		}
		}
		})
	}
}
//------------------- labeledAlt ----------------
pub type LabeledAltContextAll<'input, 'arena, Tok = CommonToken<'input>> = LabeledAltContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { ANTLRv4ParserNodeKind, LabeledAltContext, LabeledAltContextExt, RULE_labeledAlt }

pub trait LabeledAltContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    fn alternative(&self) -> Option<&'arena AlternativeContextAll<'input, 'arena, Tok>>;
    /// Retrieves first TerminalNode corresponding to token POUND
    /// Returns `None` if there is no child corresponding to token POUND
    fn POUND(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    fn identifier(&self) -> Option<&'arena IdentifierContextAll<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> LabeledAltContextAttrs<'input, 'arena, Tok> for LabeledAltContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    fn alternative(&self) -> Option<&'arena AlternativeContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    /// Retrieves first TerminalNode corresponding to token POUND
    /// Returns `None` if there is no child corresponding to token POUND
    fn POUND(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_POUND, 0)
    }
    fn identifier(&self) -> Option<&'arena IdentifierContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
}

impl<'input, 'arena, Input, TF> ANTLRv4Parser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn labeledAlt(&mut self,) -> Result<&'arena LabeledAltContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._labeledAlt(-1)
	}

	fn _labeledAlt(&mut self, _invoking_state: i32) -> Result<&'arena LabeledAltContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| LabeledAltContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena LabeledAltContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		/*------- Outer Most Alt 1 -------*/
		{
		recog._alternative(364)?;
		_la = recog.base.input.la(1);
		if _la==ANTLRv4Parser_POUND {
			{
			recog.base.match_token(ANTLRv4Parser_POUND, 365, &mut recog.err_handler)?;
			recog._identifier(366)?;
			}
		}

		}
		})
	}
}
//------------------- lexerRuleSpec ----------------
pub type LexerRuleSpecContextAll<'input, 'arena, Tok = CommonToken<'input>> = LexerRuleSpecContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { ANTLRv4ParserNodeKind, LexerRuleSpecContext, LexerRuleSpecContextExt, RULE_lexerRuleSpec }

pub trait LexerRuleSpecContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    /// Retrieves first TerminalNode corresponding to token TOKEN_REF
    /// Returns `None` if there is no child corresponding to token TOKEN_REF
    fn TOKEN_REF(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    /// Retrieves first TerminalNode corresponding to token COLON
    /// Returns `None` if there is no child corresponding to token COLON
    fn COLON(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    fn lexerRuleBlock(&self) -> Option<&'arena LexerRuleBlockContextAll<'input, 'arena, Tok>>;
    /// Retrieves first TerminalNode corresponding to token SEMI
    /// Returns `None` if there is no child corresponding to token SEMI
    fn SEMI(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    /// Retrieves first TerminalNode corresponding to token FRAGMENT
    /// Returns `None` if there is no child corresponding to token FRAGMENT
    fn FRAGMENT(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    fn optionsSpec(&self) -> Option<&'arena OptionsSpecContextAll<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> LexerRuleSpecContextAttrs<'input, 'arena, Tok> for LexerRuleSpecContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    /// Retrieves first TerminalNode corresponding to token TOKEN_REF
    /// Returns `None` if there is no child corresponding to token TOKEN_REF
    fn TOKEN_REF(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_TOKEN_REF, 0)
    }
    /// Retrieves first TerminalNode corresponding to token COLON
    /// Returns `None` if there is no child corresponding to token COLON
    fn COLON(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_COLON, 0)
    }
    fn lexerRuleBlock(&self) -> Option<&'arena LexerRuleBlockContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    /// Retrieves first TerminalNode corresponding to token SEMI
    /// Returns `None` if there is no child corresponding to token SEMI
    fn SEMI(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_SEMI, 0)
    }
    /// Retrieves first TerminalNode corresponding to token FRAGMENT
    /// Returns `None` if there is no child corresponding to token FRAGMENT
    fn FRAGMENT(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_FRAGMENT, 0)
    }
    fn optionsSpec(&self) -> Option<&'arena OptionsSpecContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
}

impl<'input, 'arena, Input, TF> ANTLRv4Parser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn lexerRuleSpec(&mut self,) -> Result<&'arena LexerRuleSpecContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._lexerRuleSpec(-1)
	}

	fn _lexerRuleSpec(&mut self, _invoking_state: i32) -> Result<&'arena LexerRuleSpecContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| LexerRuleSpecContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena LexerRuleSpecContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		/*------- Outer Most Alt 1 -------*/
		{
		_la = recog.base.input.la(1);
		while !(_la==ANTLRv4Parser_FRAGMENT) && !(_la==ANTLRv4Parser_TOKEN_REF) && recog.err_handler.sync(&mut recog.base, 370)? {
			_la = recog.base.input.la(1);
		}
		if _la==ANTLRv4Parser_FRAGMENT {
			{
			recog.base.match_token(ANTLRv4Parser_FRAGMENT, 369, &mut recog.err_handler)?;
			}
		}

		recog.base.match_token(ANTLRv4Parser_TOKEN_REF, 372, &mut recog.err_handler)?;
		_la = recog.base.input.la(1);
		while !(_la==ANTLRv4Parser_OPTIONS) && !(_la==ANTLRv4Parser_COLON) && recog.err_handler.sync(&mut recog.base, 374)? {
			_la = recog.base.input.la(1);
		}
		if _la==ANTLRv4Parser_OPTIONS {
			{
			recog._optionsSpec(373)?;
			}
		}

		recog.base.match_token(ANTLRv4Parser_COLON, 376, &mut recog.err_handler)?;
		recog._lexerRuleBlock(377)?;
		recog.base.match_token(ANTLRv4Parser_SEMI, 378, &mut recog.err_handler)?;
		}
		})
	}
}
//------------------- lexerRuleBlock ----------------
pub type LexerRuleBlockContextAll<'input, 'arena, Tok = CommonToken<'input>> = LexerRuleBlockContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { ANTLRv4ParserNodeKind, LexerRuleBlockContext, LexerRuleBlockContextExt, RULE_lexerRuleBlock }

pub trait LexerRuleBlockContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    fn lexerAltList(&self) -> Option<&'arena LexerAltListContextAll<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> LexerRuleBlockContextAttrs<'input, 'arena, Tok> for LexerRuleBlockContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    fn lexerAltList(&self) -> Option<&'arena LexerAltListContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
}

impl<'input, 'arena, Input, TF> ANTLRv4Parser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn lexerRuleBlock(&mut self,) -> Result<&'arena LexerRuleBlockContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._lexerRuleBlock(-1)
	}

	fn _lexerRuleBlock(&mut self, _invoking_state: i32) -> Result<&'arena LexerRuleBlockContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| LexerRuleBlockContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena LexerRuleBlockContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		/*------- Outer Most Alt 1 -------*/
		{
		recog._lexerAltList(380)?;
		}
		})
	}
}
//------------------- lexerAltList ----------------
pub type LexerAltListContextAll<'input, 'arena, Tok = CommonToken<'input>> = LexerAltListContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { ANTLRv4ParserNodeKind, LexerAltListContext, LexerAltListContextExt, RULE_lexerAltList }

pub trait LexerAltListContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    fn lexerAlt_all(&self) -> Vec<&'arena LexerAltContextAll<'input, 'arena, Tok>>;
    fn lexerAlt(&self, i: usize) -> Option<&'arena LexerAltContextAll<'input, 'arena, Tok>>;
    /// Retrieves all `TerminalNode`s corresponding to token OR in current rule
    fn OR_all(&self) -> Vec<&'arena TerminalNode<'input, 'arena, Tok>>;
    /// Retrieves 'i'th TerminalNode corresponding to token OR, starting from 0.
    /// Returns `None` if number of children corresponding to token OR is less than or equal to `i`.
    fn OR(&self, i: usize) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> LexerAltListContextAttrs<'input, 'arena, Tok> for LexerAltListContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    fn lexerAlt_all(&self) -> Vec<&'arena LexerAltContextAll<'input, 'arena, Tok>> {
        self.children_of_type().collect()
    }
    fn lexerAlt(&self, i: usize) -> Option<&'arena LexerAltContextAll<'input, 'arena, Tok>> {
        self.child_of_type(i)
    }
    /// Retrieves all `TerminalNode`s corresponding to token OR in current rule
    fn OR_all(&self) -> Vec<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.tokens_of_type(ANTLRv4Parser_OR).collect()
    }
    /// Retrieves 'i'th TerminalNode corresponding to token OR, starting from 0.
    /// Returns `None` if number of children corresponding to token OR is less than or equal to `i`.
    fn OR(&self, i: usize) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_OR, i)
    }
}

impl<'input, 'arena, Input, TF> ANTLRv4Parser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn lexerAltList(&mut self,) -> Result<&'arena LexerAltListContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._lexerAltList(-1)
	}

	fn _lexerAltList(&mut self, _invoking_state: i32) -> Result<&'arena LexerAltListContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::check_thread_stack!(self._lexerAltList(_invoking_state));
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| LexerAltListContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena LexerAltListContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		/*------- Outer Most Alt 1 -------*/
		{
		recog._lexerAlt(382)?;
		_la = recog.base.input.la(1);
		while _la==ANTLRv4Parser_OR {
			{
			{
			recog.base.match_token(ANTLRv4Parser_OR, 383, &mut recog.err_handler)?;
			recog._lexerAlt(384)?;
			}
			}
			_la = recog.base.input.la(1);
		}
		}
		})
	}
}
//------------------- lexerAlt ----------------
pub type LexerAltContextAll<'input, 'arena, Tok = CommonToken<'input>> = LexerAltContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { ANTLRv4ParserNodeKind, LexerAltContext, LexerAltContextExt, RULE_lexerAlt }

pub trait LexerAltContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    fn lexerElements(&self) -> Option<&'arena LexerElementsContextAll<'input, 'arena, Tok>>;
    fn lexerCommands(&self) -> Option<&'arena LexerCommandsContextAll<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> LexerAltContextAttrs<'input, 'arena, Tok> for LexerAltContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    fn lexerElements(&self) -> Option<&'arena LexerElementsContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    fn lexerCommands(&self) -> Option<&'arena LexerCommandsContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
}

impl<'input, 'arena, Input, TF> ANTLRv4Parser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn lexerAlt(&mut self,) -> Result<&'arena LexerAltContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._lexerAlt(-1)
	}

	fn _lexerAlt(&mut self, _invoking_state: i32) -> Result<&'arena LexerAltContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| LexerAltContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena LexerAltContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		match { let _sdp = recog.base.dfa_predict(36, 395)?; if _sdp == INVALID_ALT { recog.get_interpreter().adaptive_predict(36, 395, &mut recog.base)? } else { _sdp } } {
			1 =>{
				/*------- Outer Most Alt 1 -------*/
				{
				recog._lexerElements(390)?;
				_la = recog.base.input.la(1);
				if _la==ANTLRv4Parser_RARROW {
					{
					recog._lexerCommands(391)?;
					}
				}

				}
			}
		,
			2 =>{
				/*------- Outer Most Alt 2 -------*/
				{
				}
			}

			_ => {}
		}
		})
	}
}
//------------------- lexerElements ----------------
pub type LexerElementsContextAll<'input, 'arena, Tok = CommonToken<'input>> = LexerElementsContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { ANTLRv4ParserNodeKind, LexerElementsContext, LexerElementsContextExt, RULE_lexerElements }

pub trait LexerElementsContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    fn lexerElement_all(&self) -> Vec<&'arena LexerElementContextAll<'input, 'arena, Tok>>;
    fn lexerElement(&self, i: usize) -> Option<&'arena LexerElementContextAll<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> LexerElementsContextAttrs<'input, 'arena, Tok> for LexerElementsContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    fn lexerElement_all(&self) -> Vec<&'arena LexerElementContextAll<'input, 'arena, Tok>> {
        self.children_of_type().collect()
    }
    fn lexerElement(&self, i: usize) -> Option<&'arena LexerElementContextAll<'input, 'arena, Tok>> {
        self.child_of_type(i)
    }
}

impl<'input, 'arena, Input, TF> ANTLRv4Parser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn lexerElements(&mut self,) -> Result<&'arena LexerElementsContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._lexerElements(-1)
	}

	fn _lexerElements(&mut self, _invoking_state: i32) -> Result<&'arena LexerElementsContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::check_thread_stack!(self._lexerElements(_invoking_state));
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| LexerElementsContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena LexerElementsContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		match recog.base.input.la(1) {
		    ANTLRv4Parser_TOKEN_REF |ANTLRv4Parser_LEXER_CHAR_SET |ANTLRv4Parser_STRING_LITERAL |
		    ANTLRv4Parser_ACTION |ANTLRv4Parser_LPAREN |ANTLRv4Parser_DOT |ANTLRv4Parser_NOT  => {
		        /*------- Outer Most Alt 1 -------*/
		        {
		        _la = recog.base.input.la(1);
		        while !((((_la) & !0x3f) == 0 && ((1u64 << _la) & 2314) != 0) || ((((_la - 33)) & !0x3f) == 0 && ((1u64 << (_la - 33)) & 147457) != 0)) && recog.err_handler.sync(&mut recog.base, 398)? {
		        	_la = recog.base.input.la(1);
		        }
		        loop {
		        	{
		        	{
		        	recog._lexerElement(397)?;
		        	}
		        	}
		        	_la = recog.base.input.la(1);
		        	if !((((_la) & !0x3f) == 0 && ((1u64 << _la) & 2314) != 0) || ((((_la - 33)) & !0x3f) == 0 && ((1u64 << (_la - 33)) & 147457) != 0)) {break}
		        }
		        }}
		    ANTLRv4Parser_SEMI |ANTLRv4Parser_RPAREN |ANTLRv4Parser_RARROW |ANTLRv4Parser_OR  => {
		        /*------- Outer Most Alt 2 -------*/
		        {
		        }}
			_ => Err(ANTLRError::no_alt(&mut recog.base, 403))?
		}
		})
	}
}
//------------------- lexerElement ----------------
pub type LexerElementContextAll<'input, 'arena, Tok = CommonToken<'input>> = LexerElementContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { ANTLRv4ParserNodeKind, LexerElementContext, LexerElementContextExt, RULE_lexerElement }

pub trait LexerElementContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    fn lexerAtom(&self) -> Option<&'arena LexerAtomContextAll<'input, 'arena, Tok>>;
    fn ebnfSuffix(&self) -> Option<&'arena EbnfSuffixContextAll<'input, 'arena, Tok>>;
    fn lexerBlock(&self) -> Option<&'arena LexerBlockContextAll<'input, 'arena, Tok>>;
    fn actionBlock(&self) -> Option<&'arena ActionBlockContextAll<'input, 'arena, Tok>>;
    /// Retrieves first TerminalNode corresponding to token QUESTION
    /// Returns `None` if there is no child corresponding to token QUESTION
    fn QUESTION(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> LexerElementContextAttrs<'input, 'arena, Tok> for LexerElementContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    fn lexerAtom(&self) -> Option<&'arena LexerAtomContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    fn ebnfSuffix(&self) -> Option<&'arena EbnfSuffixContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    fn lexerBlock(&self) -> Option<&'arena LexerBlockContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    fn actionBlock(&self) -> Option<&'arena ActionBlockContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    /// Retrieves first TerminalNode corresponding to token QUESTION
    /// Returns `None` if there is no child corresponding to token QUESTION
    fn QUESTION(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_QUESTION, 0)
    }
}

impl<'input, 'arena, Input, TF> ANTLRv4Parser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn lexerElement(&mut self,) -> Result<&'arena LexerElementContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._lexerElement(-1)
	}

	fn _lexerElement(&mut self, _invoking_state: i32) -> Result<&'arena LexerElementContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| LexerElementContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena LexerElementContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		loop {
		match recog.base.input.la(1) {
		    ANTLRv4Parser_TOKEN_REF |ANTLRv4Parser_LEXER_CHAR_SET |ANTLRv4Parser_STRING_LITERAL |
		    ANTLRv4Parser_DOT |ANTLRv4Parser_NOT  => {
		        /*------- Outer Most Alt 1 -------*/
		        {
		        recog._lexerAtom(405)?;
		        _la = recog.base.input.la(1);
		        if ((((_la - 40)) & !0x3f) == 0 && ((1u64 << (_la - 40)) & 11) != 0) {
		        	{
		        	recog._ebnfSuffix(406)?;
		        	}
		        }

		        }}
		    ANTLRv4Parser_LPAREN  => {
		        /*------- Outer Most Alt 2 -------*/
		        {
		        recog._lexerBlock(409)?;
		        _la = recog.base.input.la(1);
		        if ((((_la - 40)) & !0x3f) == 0 && ((1u64 << (_la - 40)) & 11) != 0) {
		        	{
		        	recog._ebnfSuffix(410)?;
		        	}
		        }

		        }}
		    ANTLRv4Parser_ACTION  => {
		        /*------- Outer Most Alt 3 -------*/
		        {
		        recog._actionBlock(413)?;
		        _la = recog.base.input.la(1);
		        if _la==ANTLRv4Parser_QUESTION {
		        	{
		        	recog.base.match_token(ANTLRv4Parser_QUESTION, 414, &mut recog.err_handler)?;
		        	}
		        }

		        }}
			_ => {
				recog.base.sync_or_no_alt(417, &mut recog.err_handler)?;
				continue
			}
		}
		break
		}
		})
	}
}
//------------------- lexerBlock ----------------
pub type LexerBlockContextAll<'input, 'arena, Tok = CommonToken<'input>> = LexerBlockContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { ANTLRv4ParserNodeKind, LexerBlockContext, LexerBlockContextExt, RULE_lexerBlock }

pub trait LexerBlockContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    /// Retrieves first TerminalNode corresponding to token LPAREN
    /// Returns `None` if there is no child corresponding to token LPAREN
    fn LPAREN(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    fn lexerAltList(&self) -> Option<&'arena LexerAltListContextAll<'input, 'arena, Tok>>;
    /// Retrieves first TerminalNode corresponding to token RPAREN
    /// Returns `None` if there is no child corresponding to token RPAREN
    fn RPAREN(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> LexerBlockContextAttrs<'input, 'arena, Tok> for LexerBlockContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    /// Retrieves first TerminalNode corresponding to token LPAREN
    /// Returns `None` if there is no child corresponding to token LPAREN
    fn LPAREN(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_LPAREN, 0)
    }
    fn lexerAltList(&self) -> Option<&'arena LexerAltListContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    /// Retrieves first TerminalNode corresponding to token RPAREN
    /// Returns `None` if there is no child corresponding to token RPAREN
    fn RPAREN(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_RPAREN, 0)
    }
}

impl<'input, 'arena, Input, TF> ANTLRv4Parser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn lexerBlock(&mut self,) -> Result<&'arena LexerBlockContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._lexerBlock(-1)
	}

	fn _lexerBlock(&mut self, _invoking_state: i32) -> Result<&'arena LexerBlockContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| LexerBlockContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena LexerBlockContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		/*------- Outer Most Alt 1 -------*/
		{
		recog.base.match_token(ANTLRv4Parser_LPAREN, 419, &mut recog.err_handler)?;
		recog._lexerAltList(420)?;
		recog.base.match_token(ANTLRv4Parser_RPAREN, 421, &mut recog.err_handler)?;
		}
		})
	}
}
//------------------- lexerCommands ----------------
pub type LexerCommandsContextAll<'input, 'arena, Tok = CommonToken<'input>> = LexerCommandsContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { ANTLRv4ParserNodeKind, LexerCommandsContext, LexerCommandsContextExt, RULE_lexerCommands }

pub trait LexerCommandsContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    /// Retrieves first TerminalNode corresponding to token RARROW
    /// Returns `None` if there is no child corresponding to token RARROW
    fn RARROW(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    fn lexerCommand_all(&self) -> Vec<&'arena LexerCommandContextAll<'input, 'arena, Tok>>;
    fn lexerCommand(&self, i: usize) -> Option<&'arena LexerCommandContextAll<'input, 'arena, Tok>>;
    /// Retrieves all `TerminalNode`s corresponding to token COMMA in current rule
    fn COMMA_all(&self) -> Vec<&'arena TerminalNode<'input, 'arena, Tok>>;
    /// Retrieves 'i'th TerminalNode corresponding to token COMMA, starting from 0.
    /// Returns `None` if number of children corresponding to token COMMA is less than or equal to `i`.
    fn COMMA(&self, i: usize) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> LexerCommandsContextAttrs<'input, 'arena, Tok> for LexerCommandsContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    /// Retrieves first TerminalNode corresponding to token RARROW
    /// Returns `None` if there is no child corresponding to token RARROW
    fn RARROW(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_RARROW, 0)
    }
    fn lexerCommand_all(&self) -> Vec<&'arena LexerCommandContextAll<'input, 'arena, Tok>> {
        self.children_of_type().collect()
    }
    fn lexerCommand(&self, i: usize) -> Option<&'arena LexerCommandContextAll<'input, 'arena, Tok>> {
        self.child_of_type(i)
    }
    /// Retrieves all `TerminalNode`s corresponding to token COMMA in current rule
    fn COMMA_all(&self) -> Vec<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.tokens_of_type(ANTLRv4Parser_COMMA).collect()
    }
    /// Retrieves 'i'th TerminalNode corresponding to token COMMA, starting from 0.
    /// Returns `None` if number of children corresponding to token COMMA is less than or equal to `i`.
    fn COMMA(&self, i: usize) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_COMMA, i)
    }
}

impl<'input, 'arena, Input, TF> ANTLRv4Parser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn lexerCommands(&mut self,) -> Result<&'arena LexerCommandsContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._lexerCommands(-1)
	}

	fn _lexerCommands(&mut self, _invoking_state: i32) -> Result<&'arena LexerCommandsContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::check_thread_stack!(self._lexerCommands(_invoking_state));
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| LexerCommandsContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena LexerCommandsContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		/*------- Outer Most Alt 1 -------*/
		{
		recog.base.match_token(ANTLRv4Parser_RARROW, 423, &mut recog.err_handler)?;
		recog._lexerCommand(424)?;
		_la = recog.base.input.la(1);
		while _la==ANTLRv4Parser_COMMA {
			{
			{
			recog.base.match_token(ANTLRv4Parser_COMMA, 425, &mut recog.err_handler)?;
			recog._lexerCommand(426)?;
			}
			}
			_la = recog.base.input.la(1);
		}
		}
		})
	}
}
//------------------- lexerCommand ----------------
pub type LexerCommandContextAll<'input, 'arena, Tok = CommonToken<'input>> = LexerCommandContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { ANTLRv4ParserNodeKind, LexerCommandContext, LexerCommandContextExt, RULE_lexerCommand }

pub trait LexerCommandContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    fn lexerCommandName(&self) -> Option<&'arena LexerCommandNameContextAll<'input, 'arena, Tok>>;
    /// Retrieves first TerminalNode corresponding to token LPAREN
    /// Returns `None` if there is no child corresponding to token LPAREN
    fn LPAREN(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    fn lexerCommandExpr(&self) -> Option<&'arena LexerCommandExprContextAll<'input, 'arena, Tok>>;
    /// Retrieves first TerminalNode corresponding to token RPAREN
    /// Returns `None` if there is no child corresponding to token RPAREN
    fn RPAREN(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> LexerCommandContextAttrs<'input, 'arena, Tok> for LexerCommandContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    fn lexerCommandName(&self) -> Option<&'arena LexerCommandNameContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    /// Retrieves first TerminalNode corresponding to token LPAREN
    /// Returns `None` if there is no child corresponding to token LPAREN
    fn LPAREN(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_LPAREN, 0)
    }
    fn lexerCommandExpr(&self) -> Option<&'arena LexerCommandExprContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    /// Retrieves first TerminalNode corresponding to token RPAREN
    /// Returns `None` if there is no child corresponding to token RPAREN
    fn RPAREN(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_RPAREN, 0)
    }
}

impl<'input, 'arena, Input, TF> ANTLRv4Parser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn lexerCommand(&mut self,) -> Result<&'arena LexerCommandContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._lexerCommand(-1)
	}

	fn _lexerCommand(&mut self, _invoking_state: i32) -> Result<&'arena LexerCommandContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| LexerCommandContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena LexerCommandContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		match { let _sdp = recog.base.dfa_predict_sync(44, 438, &mut recog.err_handler)?; _sdp } {
			1 =>{
				/*------- Outer Most Alt 1 -------*/
				{
				recog._lexerCommandName(432)?;
				recog.base.match_token(ANTLRv4Parser_LPAREN, 433, &mut recog.err_handler)?;
				recog._lexerCommandExpr(434)?;
				recog.base.match_token(ANTLRv4Parser_RPAREN, 435, &mut recog.err_handler)?;
				}
			}
		,
			2 =>{
				/*------- Outer Most Alt 2 -------*/
				{
				recog._lexerCommandName(437)?;
				}
			}

			_ => {}
		}
		})
	}
}
//------------------- lexerCommandName ----------------
pub type LexerCommandNameContextAll<'input, 'arena, Tok = CommonToken<'input>> = LexerCommandNameContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { ANTLRv4ParserNodeKind, LexerCommandNameContext, LexerCommandNameContextExt, RULE_lexerCommandName }

pub trait LexerCommandNameContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    fn identifier(&self) -> Option<&'arena IdentifierContextAll<'input, 'arena, Tok>>;
    /// Retrieves first TerminalNode corresponding to token MODE
    /// Returns `None` if there is no child corresponding to token MODE
    fn MODE(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> LexerCommandNameContextAttrs<'input, 'arena, Tok> for LexerCommandNameContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    fn identifier(&self) -> Option<&'arena IdentifierContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    /// Retrieves first TerminalNode corresponding to token MODE
    /// Returns `None` if there is no child corresponding to token MODE
    fn MODE(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_MODE, 0)
    }
}

impl<'input, 'arena, Input, TF> ANTLRv4Parser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn lexerCommandName(&mut self,) -> Result<&'arena LexerCommandNameContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._lexerCommandName(-1)
	}

	fn _lexerCommandName(&mut self, _invoking_state: i32) -> Result<&'arena LexerCommandNameContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| LexerCommandNameContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena LexerCommandNameContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		loop {
		match recog.base.input.la(1) {
		    ANTLRv4Parser_TOKEN_REF |ANTLRv4Parser_RULE_REF  => {
		        /*------- Outer Most Alt 1 -------*/
		        {
		        recog._identifier(440)?;
		        }}
		    ANTLRv4Parser_MODE  => {
		        /*------- Outer Most Alt 2 -------*/
		        {
		        recog.base.match_token(ANTLRv4Parser_MODE, 441, &mut recog.err_handler)?;
		        }}
			_ => {
				recog.base.sync_or_no_alt(442, &mut recog.err_handler)?;
				continue
			}
		}
		break
		}
		})
	}
}
//------------------- lexerCommandExpr ----------------
pub type LexerCommandExprContextAll<'input, 'arena, Tok = CommonToken<'input>> = LexerCommandExprContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { ANTLRv4ParserNodeKind, LexerCommandExprContext, LexerCommandExprContextExt, RULE_lexerCommandExpr }

pub trait LexerCommandExprContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    fn identifier(&self) -> Option<&'arena IdentifierContextAll<'input, 'arena, Tok>>;
    /// Retrieves first TerminalNode corresponding to token INT
    /// Returns `None` if there is no child corresponding to token INT
    fn INT(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> LexerCommandExprContextAttrs<'input, 'arena, Tok> for LexerCommandExprContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    fn identifier(&self) -> Option<&'arena IdentifierContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    /// Retrieves first TerminalNode corresponding to token INT
    /// Returns `None` if there is no child corresponding to token INT
    fn INT(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_INT, 0)
    }
}

impl<'input, 'arena, Input, TF> ANTLRv4Parser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn lexerCommandExpr(&mut self,) -> Result<&'arena LexerCommandExprContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._lexerCommandExpr(-1)
	}

	fn _lexerCommandExpr(&mut self, _invoking_state: i32) -> Result<&'arena LexerCommandExprContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| LexerCommandExprContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena LexerCommandExprContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		loop {
		match recog.base.input.la(1) {
		    ANTLRv4Parser_TOKEN_REF |ANTLRv4Parser_RULE_REF  => {
		        /*------- Outer Most Alt 1 -------*/
		        {
		        recog._identifier(444)?;
		        }}
		    ANTLRv4Parser_INT  => {
		        /*------- Outer Most Alt 2 -------*/
		        {
		        recog.base.match_token(ANTLRv4Parser_INT, 445, &mut recog.err_handler)?;
		        }}
			_ => {
				recog.base.sync_or_no_alt(446, &mut recog.err_handler)?;
				continue
			}
		}
		break
		}
		})
	}
}
//------------------- altList ----------------
pub type AltListContextAll<'input, 'arena, Tok = CommonToken<'input>> = AltListContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { ANTLRv4ParserNodeKind, AltListContext, AltListContextExt, RULE_altList }

pub trait AltListContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    fn alternative_all(&self) -> Vec<&'arena AlternativeContextAll<'input, 'arena, Tok>>;
    fn alternative(&self, i: usize) -> Option<&'arena AlternativeContextAll<'input, 'arena, Tok>>;
    /// Retrieves all `TerminalNode`s corresponding to token OR in current rule
    fn OR_all(&self) -> Vec<&'arena TerminalNode<'input, 'arena, Tok>>;
    /// Retrieves 'i'th TerminalNode corresponding to token OR, starting from 0.
    /// Returns `None` if number of children corresponding to token OR is less than or equal to `i`.
    fn OR(&self, i: usize) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> AltListContextAttrs<'input, 'arena, Tok> for AltListContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    fn alternative_all(&self) -> Vec<&'arena AlternativeContextAll<'input, 'arena, Tok>> {
        self.children_of_type().collect()
    }
    fn alternative(&self, i: usize) -> Option<&'arena AlternativeContextAll<'input, 'arena, Tok>> {
        self.child_of_type(i)
    }
    /// Retrieves all `TerminalNode`s corresponding to token OR in current rule
    fn OR_all(&self) -> Vec<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.tokens_of_type(ANTLRv4Parser_OR).collect()
    }
    /// Retrieves 'i'th TerminalNode corresponding to token OR, starting from 0.
    /// Returns `None` if number of children corresponding to token OR is less than or equal to `i`.
    fn OR(&self, i: usize) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_OR, i)
    }
}

impl<'input, 'arena, Input, TF> ANTLRv4Parser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn altList(&mut self,) -> Result<&'arena AltListContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._altList(-1)
	}

	fn _altList(&mut self, _invoking_state: i32) -> Result<&'arena AltListContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| AltListContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena AltListContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		/*------- Outer Most Alt 1 -------*/
		{
		recog._alternative(448)?;
		_la = recog.base.input.la(1);
		while _la==ANTLRv4Parser_OR {
			{
			{
			recog.base.match_token(ANTLRv4Parser_OR, 449, &mut recog.err_handler)?;
			recog._alternative(450)?;
			}
			}
			_la = recog.base.input.la(1);
		}
		}
		})
	}
}
//------------------- alternative ----------------
pub type AlternativeContextAll<'input, 'arena, Tok = CommonToken<'input>> = AlternativeContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { ANTLRv4ParserNodeKind, AlternativeContext, AlternativeContextExt, RULE_alternative }

pub trait AlternativeContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    fn elementOptions(&self) -> Option<&'arena ElementOptionsContextAll<'input, 'arena, Tok>>;
    fn element_all(&self) -> Vec<&'arena ElementContextAll<'input, 'arena, Tok>>;
    fn element(&self, i: usize) -> Option<&'arena ElementContextAll<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> AlternativeContextAttrs<'input, 'arena, Tok> for AlternativeContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    fn elementOptions(&self) -> Option<&'arena ElementOptionsContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    fn element_all(&self) -> Vec<&'arena ElementContextAll<'input, 'arena, Tok>> {
        self.children_of_type().collect()
    }
    fn element(&self, i: usize) -> Option<&'arena ElementContextAll<'input, 'arena, Tok>> {
        self.child_of_type(i)
    }
}

impl<'input, 'arena, Input, TF> ANTLRv4Parser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn alternative(&mut self,) -> Result<&'arena AlternativeContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._alternative(-1)
	}

	fn _alternative(&mut self, _invoking_state: i32) -> Result<&'arena AlternativeContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| AlternativeContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena AlternativeContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		match recog.base.input.la(1) {
		    ANTLRv4Parser_TOKEN_REF |ANTLRv4Parser_RULE_REF |ANTLRv4Parser_STRING_LITERAL |
		    ANTLRv4Parser_ACTION |ANTLRv4Parser_LPAREN |ANTLRv4Parser_LT |ANTLRv4Parser_DOT |
		    ANTLRv4Parser_NOT  => {
		        /*------- Outer Most Alt 1 -------*/
		        {
		        _la = recog.base.input.la(1);
		        while !(_la==ANTLRv4Parser_LT) && !((((_la) & !0x3f) == 0 && ((1u64 << _la) & 2310) != 0) || ((((_la - 33)) & !0x3f) == 0 && ((1u64 << (_la - 33)) & 147457) != 0)) && recog.err_handler.sync(&mut recog.base, 457)? {
		        	_la = recog.base.input.la(1);
		        }
		        if _la==ANTLRv4Parser_LT {
		        	{
		        	recog._elementOptions(456)?;
		        	}
		        }

		        _la = recog.base.input.la(1);
		        while !((((_la) & !0x3f) == 0 && ((1u64 << _la) & 2310) != 0) || ((((_la - 33)) & !0x3f) == 0 && ((1u64 << (_la - 33)) & 147457) != 0)) && recog.err_handler.sync(&mut recog.base, 460)? {
		        	_la = recog.base.input.la(1);
		        }
		        loop {
		        	{
		        	{
		        	recog._element(459)?;
		        	}
		        	}
		        	_la = recog.base.input.la(1);
		        	if !((((_la) & !0x3f) == 0 && ((1u64 << _la) & 2310) != 0) || ((((_la - 33)) & !0x3f) == 0 && ((1u64 << (_la - 33)) & 147457) != 0)) {break}
		        }
		        }}
		    ANTLRv4Parser_SEMI |ANTLRv4Parser_RPAREN |ANTLRv4Parser_OR |ANTLRv4Parser_POUND  => {
		        /*------- Outer Most Alt 2 -------*/
		        {
		        }}
			_ => Err(ANTLRError::no_alt(&mut recog.base, 465))?
		}
		})
	}
}
//------------------- element ----------------
pub type ElementContextAll<'input, 'arena, Tok = CommonToken<'input>> = ElementContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { ANTLRv4ParserNodeKind, ElementContext, ElementContextExt, RULE_element }

pub trait ElementContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    fn labeledElement(&self) -> Option<&'arena LabeledElementContextAll<'input, 'arena, Tok>>;
    fn ebnfSuffix(&self) -> Option<&'arena EbnfSuffixContextAll<'input, 'arena, Tok>>;
    fn atom(&self) -> Option<&'arena AtomContextAll<'input, 'arena, Tok>>;
    fn ebnf(&self) -> Option<&'arena EbnfContextAll<'input, 'arena, Tok>>;
    fn actionBlock(&self) -> Option<&'arena ActionBlockContextAll<'input, 'arena, Tok>>;
    /// Retrieves first TerminalNode corresponding to token QUESTION
    /// Returns `None` if there is no child corresponding to token QUESTION
    fn QUESTION(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    fn predicateOptions(&self) -> Option<&'arena PredicateOptionsContextAll<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> ElementContextAttrs<'input, 'arena, Tok> for ElementContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    fn labeledElement(&self) -> Option<&'arena LabeledElementContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    fn ebnfSuffix(&self) -> Option<&'arena EbnfSuffixContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    fn atom(&self) -> Option<&'arena AtomContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    fn ebnf(&self) -> Option<&'arena EbnfContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    fn actionBlock(&self) -> Option<&'arena ActionBlockContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    /// Retrieves first TerminalNode corresponding to token QUESTION
    /// Returns `None` if there is no child corresponding to token QUESTION
    fn QUESTION(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_QUESTION, 0)
    }
    fn predicateOptions(&self) -> Option<&'arena PredicateOptionsContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
}

impl<'input, 'arena, Input, TF> ANTLRv4Parser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn element(&mut self,) -> Result<&'arena ElementContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._element(-1)
	}

	fn _element(&mut self, _invoking_state: i32) -> Result<&'arena ElementContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::check_thread_stack!(self._element(_invoking_state));
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| ElementContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena ElementContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		match { let _sdp = recog.base.dfa_predict_sync(55, 485, &mut recog.err_handler)?; _sdp } {
			1 =>{
				/*------- Outer Most Alt 1 -------*/
				{
				recog._labeledElement(467)?;
				match recog.base.input.la(1) {
				    ANTLRv4Parser_QUESTION |ANTLRv4Parser_STAR |ANTLRv4Parser_PLUS  => {
				        {
				        recog._ebnfSuffix(468)?;
				        }}
				    ANTLRv4Parser_TOKEN_REF |ANTLRv4Parser_RULE_REF |ANTLRv4Parser_STRING_LITERAL |
				    ANTLRv4Parser_ACTION |ANTLRv4Parser_SEMI |ANTLRv4Parser_LPAREN |
				    ANTLRv4Parser_RPAREN |ANTLRv4Parser_OR |ANTLRv4Parser_DOT |ANTLRv4Parser_POUND |
				    ANTLRv4Parser_NOT  => {
				        {
				        }}
					_ => Err(ANTLRError::no_alt(&mut recog.base, 470))?
				}
				}
			}
		,
			2 =>{
				/*------- Outer Most Alt 2 -------*/
				{
				recog._atom(472)?;
				match recog.base.input.la(1) {
				    ANTLRv4Parser_QUESTION |ANTLRv4Parser_STAR |ANTLRv4Parser_PLUS  => {
				        {
				        recog._ebnfSuffix(473)?;
				        }}
				    ANTLRv4Parser_TOKEN_REF |ANTLRv4Parser_RULE_REF |ANTLRv4Parser_STRING_LITERAL |
				    ANTLRv4Parser_ACTION |ANTLRv4Parser_SEMI |ANTLRv4Parser_LPAREN |
				    ANTLRv4Parser_RPAREN |ANTLRv4Parser_OR |ANTLRv4Parser_DOT |ANTLRv4Parser_POUND |
				    ANTLRv4Parser_NOT  => {
				        {
				        }}
					_ => Err(ANTLRError::no_alt(&mut recog.base, 475))?
				}
				}
			}
		,
			3 =>{
				/*------- Outer Most Alt 3 -------*/
				{
				recog._ebnf(477)?;
				}
			}
		,
			4 =>{
				/*------- Outer Most Alt 4 -------*/
				{
				recog._actionBlock(478)?;
				_la = recog.base.input.la(1);
				if _la==ANTLRv4Parser_QUESTION {
					{
					recog.base.match_token(ANTLRv4Parser_QUESTION, 479, &mut recog.err_handler)?;
					}
				}

				_la = recog.base.input.la(1);
				if _la==ANTLRv4Parser_LT {
					{
					recog._predicateOptions(482)?;
					}
				}

				}
			}

			_ => {}
		}
		})
	}
}
//------------------- predicateOptions ----------------
pub type PredicateOptionsContextAll<'input, 'arena, Tok = CommonToken<'input>> = PredicateOptionsContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { ANTLRv4ParserNodeKind, PredicateOptionsContext, PredicateOptionsContextExt, RULE_predicateOptions }

pub trait PredicateOptionsContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    /// Retrieves first TerminalNode corresponding to token LT
    /// Returns `None` if there is no child corresponding to token LT
    fn LT(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    fn predicateOption_all(&self) -> Vec<&'arena PredicateOptionContextAll<'input, 'arena, Tok>>;
    fn predicateOption(&self, i: usize) -> Option<&'arena PredicateOptionContextAll<'input, 'arena, Tok>>;
    /// Retrieves first TerminalNode corresponding to token GT
    /// Returns `None` if there is no child corresponding to token GT
    fn GT(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    /// Retrieves all `TerminalNode`s corresponding to token COMMA in current rule
    fn COMMA_all(&self) -> Vec<&'arena TerminalNode<'input, 'arena, Tok>>;
    /// Retrieves 'i'th TerminalNode corresponding to token COMMA, starting from 0.
    /// Returns `None` if number of children corresponding to token COMMA is less than or equal to `i`.
    fn COMMA(&self, i: usize) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> PredicateOptionsContextAttrs<'input, 'arena, Tok> for PredicateOptionsContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    /// Retrieves first TerminalNode corresponding to token LT
    /// Returns `None` if there is no child corresponding to token LT
    fn LT(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_LT, 0)
    }
    fn predicateOption_all(&self) -> Vec<&'arena PredicateOptionContextAll<'input, 'arena, Tok>> {
        self.children_of_type().collect()
    }
    fn predicateOption(&self, i: usize) -> Option<&'arena PredicateOptionContextAll<'input, 'arena, Tok>> {
        self.child_of_type(i)
    }
    /// Retrieves first TerminalNode corresponding to token GT
    /// Returns `None` if there is no child corresponding to token GT
    fn GT(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_GT, 0)
    }
    /// Retrieves all `TerminalNode`s corresponding to token COMMA in current rule
    fn COMMA_all(&self) -> Vec<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.tokens_of_type(ANTLRv4Parser_COMMA).collect()
    }
    /// Retrieves 'i'th TerminalNode corresponding to token COMMA, starting from 0.
    /// Returns `None` if number of children corresponding to token COMMA is less than or equal to `i`.
    fn COMMA(&self, i: usize) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_COMMA, i)
    }
}

impl<'input, 'arena, Input, TF> ANTLRv4Parser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn predicateOptions(&mut self,) -> Result<&'arena PredicateOptionsContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._predicateOptions(-1)
	}

	fn _predicateOptions(&mut self, _invoking_state: i32) -> Result<&'arena PredicateOptionsContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| PredicateOptionsContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena PredicateOptionsContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		/*------- Outer Most Alt 1 -------*/
		{
		recog.base.match_token(ANTLRv4Parser_LT, 487, &mut recog.err_handler)?;
		recog._predicateOption(488)?;
		_la = recog.base.input.la(1);
		while !(_la==ANTLRv4Parser_COMMA) && !(_la==ANTLRv4Parser_GT) && recog.err_handler.sync(&mut recog.base, 493)? {
			_la = recog.base.input.la(1);
		}
		while _la==ANTLRv4Parser_COMMA {
			{
			{
			recog.base.match_token(ANTLRv4Parser_COMMA, 489, &mut recog.err_handler)?;
			recog._predicateOption(490)?;
			}
			}
			_la = recog.base.input.la(1);
			while !(_la==ANTLRv4Parser_COMMA) && !(_la==ANTLRv4Parser_GT) && recog.err_handler.sync(&mut recog.base, 495)? {
				_la = recog.base.input.la(1);
			}
		}
		recog.base.match_token(ANTLRv4Parser_GT, 496, &mut recog.err_handler)?;
		}
		})
	}
}
//------------------- predicateOption ----------------
pub type PredicateOptionContextAll<'input, 'arena, Tok = CommonToken<'input>> = PredicateOptionContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { ANTLRv4ParserNodeKind, PredicateOptionContext, PredicateOptionContextExt, RULE_predicateOption }

pub trait PredicateOptionContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    fn elementOption(&self) -> Option<&'arena ElementOptionContextAll<'input, 'arena, Tok>>;
    fn identifier(&self) -> Option<&'arena IdentifierContextAll<'input, 'arena, Tok>>;
    /// Retrieves first TerminalNode corresponding to token ASSIGN
    /// Returns `None` if there is no child corresponding to token ASSIGN
    fn ASSIGN(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    fn actionBlock(&self) -> Option<&'arena ActionBlockContextAll<'input, 'arena, Tok>>;
    /// Retrieves first TerminalNode corresponding to token INT
    /// Returns `None` if there is no child corresponding to token INT
    fn INT(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    /// Retrieves first TerminalNode corresponding to token STRING_LITERAL
    /// Returns `None` if there is no child corresponding to token STRING_LITERAL
    fn STRING_LITERAL(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> PredicateOptionContextAttrs<'input, 'arena, Tok> for PredicateOptionContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    fn elementOption(&self) -> Option<&'arena ElementOptionContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    fn identifier(&self) -> Option<&'arena IdentifierContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    /// Retrieves first TerminalNode corresponding to token ASSIGN
    /// Returns `None` if there is no child corresponding to token ASSIGN
    fn ASSIGN(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_ASSIGN, 0)
    }
    fn actionBlock(&self) -> Option<&'arena ActionBlockContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    /// Retrieves first TerminalNode corresponding to token INT
    /// Returns `None` if there is no child corresponding to token INT
    fn INT(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_INT, 0)
    }
    /// Retrieves first TerminalNode corresponding to token STRING_LITERAL
    /// Returns `None` if there is no child corresponding to token STRING_LITERAL
    fn STRING_LITERAL(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_STRING_LITERAL, 0)
    }
}

impl<'input, 'arena, Input, TF> ANTLRv4Parser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn predicateOption(&mut self,) -> Result<&'arena PredicateOptionContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._predicateOption(-1)
	}

	fn _predicateOption(&mut self, _invoking_state: i32) -> Result<&'arena PredicateOptionContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::check_thread_stack!(self._predicateOption(_invoking_state));
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| PredicateOptionContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena PredicateOptionContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		match { let _sdp = recog.base.dfa_predict_sync(58, 506, &mut recog.err_handler)?; if _sdp == INVALID_ALT { recog.base.adaptive_predict_sync(58, 506, &mut recog.err_handler)? } else { _sdp } } {
			1 =>{
				/*------- Outer Most Alt 1 -------*/
				{
				recog._elementOption(498)?;
				}
			}
		,
			2 =>{
				/*------- Outer Most Alt 2 -------*/
				{
				recog._identifier(499)?;
				recog.base.match_token(ANTLRv4Parser_ASSIGN, 500, &mut recog.err_handler)?;
				loop {
				match recog.base.input.la(1) {
				    ANTLRv4Parser_ACTION  => {
				        {
				        recog._actionBlock(501)?;
				        }}
				    ANTLRv4Parser_INT  => {
				        {
				        recog.base.match_token(ANTLRv4Parser_INT, 502, &mut recog.err_handler)?;
				        }}
				    ANTLRv4Parser_STRING_LITERAL  => {
				        {
				        recog.base.match_token(ANTLRv4Parser_STRING_LITERAL, 503, &mut recog.err_handler)?;
				        }}
					_ => {
						recog.base.sync_or_no_alt(504, &mut recog.err_handler)?;
						continue
					}
				}
				break
				}
				}
			}

			_ => {}
		}
		})
	}
}
//------------------- labeledElement ----------------
pub type LabeledElementContextAll<'input, 'arena, Tok = CommonToken<'input>> = LabeledElementContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { ANTLRv4ParserNodeKind, LabeledElementContext, LabeledElementContextExt, RULE_labeledElement }

pub trait LabeledElementContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    fn identifier(&self) -> Option<&'arena IdentifierContextAll<'input, 'arena, Tok>>;
    /// Retrieves first TerminalNode corresponding to token ASSIGN
    /// Returns `None` if there is no child corresponding to token ASSIGN
    fn ASSIGN(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    /// Retrieves first TerminalNode corresponding to token PLUS_ASSIGN
    /// Returns `None` if there is no child corresponding to token PLUS_ASSIGN
    fn PLUS_ASSIGN(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    fn atom(&self) -> Option<&'arena AtomContextAll<'input, 'arena, Tok>>;
    fn block(&self) -> Option<&'arena BlockContextAll<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> LabeledElementContextAttrs<'input, 'arena, Tok> for LabeledElementContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    fn identifier(&self) -> Option<&'arena IdentifierContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    /// Retrieves first TerminalNode corresponding to token ASSIGN
    /// Returns `None` if there is no child corresponding to token ASSIGN
    fn ASSIGN(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_ASSIGN, 0)
    }
    /// Retrieves first TerminalNode corresponding to token PLUS_ASSIGN
    /// Returns `None` if there is no child corresponding to token PLUS_ASSIGN
    fn PLUS_ASSIGN(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_PLUS_ASSIGN, 0)
    }
    fn atom(&self) -> Option<&'arena AtomContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    fn block(&self) -> Option<&'arena BlockContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
}

impl<'input, 'arena, Input, TF> ANTLRv4Parser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn labeledElement(&mut self,) -> Result<&'arena LabeledElementContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._labeledElement(-1)
	}

	fn _labeledElement(&mut self, _invoking_state: i32) -> Result<&'arena LabeledElementContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::check_thread_stack!(self._labeledElement(_invoking_state));
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| LabeledElementContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena LabeledElementContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		/*------- Outer Most Alt 1 -------*/
		{
		recog._identifier(508)?;
		_la = recog.base.input.la(1);
		if { !(_la==ANTLRv4Parser_ASSIGN || _la==ANTLRv4Parser_PLUS_ASSIGN) } {
			recog.err_handler.recover_inline(&mut recog.base, 509)?;
		}
		else {
			if recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
			recog.err_handler.report_match(&mut recog.base);
			recog.base.consume(&mut recog.err_handler)?;
		}
		loop {
		match recog.base.input.la(1) {
		    ANTLRv4Parser_TOKEN_REF |ANTLRv4Parser_RULE_REF |ANTLRv4Parser_STRING_LITERAL |
		    ANTLRv4Parser_DOT |ANTLRv4Parser_NOT  => {
		        {
		        recog._atom(510)?;
		        }}
		    ANTLRv4Parser_LPAREN  => {
		        {
		        recog._block(511)?;
		        }}
			_ => {
				recog.base.sync_or_no_alt(512, &mut recog.err_handler)?;
				continue
			}
		}
		break
		}
		}
		})
	}
}
//------------------- ebnf ----------------
pub type EbnfContextAll<'input, 'arena, Tok = CommonToken<'input>> = EbnfContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { ANTLRv4ParserNodeKind, EbnfContext, EbnfContextExt, RULE_ebnf }

pub trait EbnfContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    fn block(&self) -> Option<&'arena BlockContextAll<'input, 'arena, Tok>>;
    fn blockSuffix(&self) -> Option<&'arena BlockSuffixContextAll<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> EbnfContextAttrs<'input, 'arena, Tok> for EbnfContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    fn block(&self) -> Option<&'arena BlockContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    fn blockSuffix(&self) -> Option<&'arena BlockSuffixContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
}

impl<'input, 'arena, Input, TF> ANTLRv4Parser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn ebnf(&mut self,) -> Result<&'arena EbnfContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._ebnf(-1)
	}

	fn _ebnf(&mut self, _invoking_state: i32) -> Result<&'arena EbnfContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::check_thread_stack!(self._ebnf(_invoking_state));
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| EbnfContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena EbnfContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		/*------- Outer Most Alt 1 -------*/
		{
		recog._block(514)?;
		_la = recog.base.input.la(1);
		if ((((_la - 40)) & !0x3f) == 0 && ((1u64 << (_la - 40)) & 11) != 0) {
			{
			recog._blockSuffix(515)?;
			}
		}

		}
		})
	}
}
//------------------- blockSuffix ----------------
pub type BlockSuffixContextAll<'input, 'arena, Tok = CommonToken<'input>> = BlockSuffixContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { ANTLRv4ParserNodeKind, BlockSuffixContext, BlockSuffixContextExt, RULE_blockSuffix }

pub trait BlockSuffixContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    fn ebnfSuffix(&self) -> Option<&'arena EbnfSuffixContextAll<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> BlockSuffixContextAttrs<'input, 'arena, Tok> for BlockSuffixContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    fn ebnfSuffix(&self) -> Option<&'arena EbnfSuffixContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
}

impl<'input, 'arena, Input, TF> ANTLRv4Parser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn blockSuffix(&mut self,) -> Result<&'arena BlockSuffixContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._blockSuffix(-1)
	}

	fn _blockSuffix(&mut self, _invoking_state: i32) -> Result<&'arena BlockSuffixContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| BlockSuffixContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena BlockSuffixContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		/*------- Outer Most Alt 1 -------*/
		{
		recog._ebnfSuffix(518)?;
		}
		})
	}
}
//------------------- ebnfSuffix ----------------
pub type EbnfSuffixContextAll<'input, 'arena, Tok = CommonToken<'input>> = EbnfSuffixContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { ANTLRv4ParserNodeKind, EbnfSuffixContext, EbnfSuffixContextExt, RULE_ebnfSuffix }

pub trait EbnfSuffixContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    /// Retrieves all `TerminalNode`s corresponding to token QUESTION in current rule
    fn QUESTION_all(&self) -> Vec<&'arena TerminalNode<'input, 'arena, Tok>>;
    /// Retrieves 'i'th TerminalNode corresponding to token QUESTION, starting from 0.
    /// Returns `None` if number of children corresponding to token QUESTION is less than or equal to `i`.
    fn QUESTION(&self, i: usize) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    /// Retrieves first TerminalNode corresponding to token STAR
    /// Returns `None` if there is no child corresponding to token STAR
    fn STAR(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    /// Retrieves first TerminalNode corresponding to token PLUS
    /// Returns `None` if there is no child corresponding to token PLUS
    fn PLUS(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> EbnfSuffixContextAttrs<'input, 'arena, Tok> for EbnfSuffixContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    /// Retrieves all `TerminalNode`s corresponding to token QUESTION in current rule
    fn QUESTION_all(&self) -> Vec<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.tokens_of_type(ANTLRv4Parser_QUESTION).collect()
    }
    /// Retrieves 'i'th TerminalNode corresponding to token QUESTION, starting from 0.
    /// Returns `None` if number of children corresponding to token QUESTION is less than or equal to `i`.
    fn QUESTION(&self, i: usize) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_QUESTION, i)
    }
    /// Retrieves first TerminalNode corresponding to token STAR
    /// Returns `None` if there is no child corresponding to token STAR
    fn STAR(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_STAR, 0)
    }
    /// Retrieves first TerminalNode corresponding to token PLUS
    /// Returns `None` if there is no child corresponding to token PLUS
    fn PLUS(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_PLUS, 0)
    }
}

impl<'input, 'arena, Input, TF> ANTLRv4Parser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn ebnfSuffix(&mut self,) -> Result<&'arena EbnfSuffixContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._ebnfSuffix(-1)
	}

	fn _ebnfSuffix(&mut self, _invoking_state: i32) -> Result<&'arena EbnfSuffixContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| EbnfSuffixContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena EbnfSuffixContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		loop {
		match recog.base.input.la(1) {
		    ANTLRv4Parser_QUESTION  => {
		        /*------- Outer Most Alt 1 -------*/
		        {
		        recog.base.match_token(ANTLRv4Parser_QUESTION, 520, &mut recog.err_handler)?;
		        _la = recog.base.input.la(1);
		        if _la==ANTLRv4Parser_QUESTION {
		        	{
		        	recog.base.match_token(ANTLRv4Parser_QUESTION, 521, &mut recog.err_handler)?;
		        	}
		        }

		        }}
		    ANTLRv4Parser_STAR  => {
		        /*------- Outer Most Alt 2 -------*/
		        {
		        recog.base.match_token(ANTLRv4Parser_STAR, 524, &mut recog.err_handler)?;
		        _la = recog.base.input.la(1);
		        if _la==ANTLRv4Parser_QUESTION {
		        	{
		        	recog.base.match_token(ANTLRv4Parser_QUESTION, 525, &mut recog.err_handler)?;
		        	}
		        }

		        }}
		    ANTLRv4Parser_PLUS  => {
		        /*------- Outer Most Alt 3 -------*/
		        {
		        recog.base.match_token(ANTLRv4Parser_PLUS, 528, &mut recog.err_handler)?;
		        _la = recog.base.input.la(1);
		        if _la==ANTLRv4Parser_QUESTION {
		        	{
		        	recog.base.match_token(ANTLRv4Parser_QUESTION, 529, &mut recog.err_handler)?;
		        	}
		        }

		        }}
			_ => {
				recog.base.sync_or_no_alt(532, &mut recog.err_handler)?;
				continue
			}
		}
		break
		}
		})
	}
}
//------------------- lexerAtom ----------------
pub type LexerAtomContextAll<'input, 'arena, Tok = CommonToken<'input>> = LexerAtomContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { ANTLRv4ParserNodeKind, LexerAtomContext, LexerAtomContextExt, RULE_lexerAtom }

pub trait LexerAtomContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    fn characterRange(&self) -> Option<&'arena CharacterRangeContextAll<'input, 'arena, Tok>>;
    fn terminalDef(&self) -> Option<&'arena TerminalDefContextAll<'input, 'arena, Tok>>;
    fn notSet(&self) -> Option<&'arena NotSetContextAll<'input, 'arena, Tok>>;
    /// Retrieves first TerminalNode corresponding to token LEXER_CHAR_SET
    /// Returns `None` if there is no child corresponding to token LEXER_CHAR_SET
    fn LEXER_CHAR_SET(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    fn wildcard(&self) -> Option<&'arena WildcardContextAll<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> LexerAtomContextAttrs<'input, 'arena, Tok> for LexerAtomContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    fn characterRange(&self) -> Option<&'arena CharacterRangeContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    fn terminalDef(&self) -> Option<&'arena TerminalDefContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    fn notSet(&self) -> Option<&'arena NotSetContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    /// Retrieves first TerminalNode corresponding to token LEXER_CHAR_SET
    /// Returns `None` if there is no child corresponding to token LEXER_CHAR_SET
    fn LEXER_CHAR_SET(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_LEXER_CHAR_SET, 0)
    }
    fn wildcard(&self) -> Option<&'arena WildcardContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
}

impl<'input, 'arena, Input, TF> ANTLRv4Parser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn lexerAtom(&mut self,) -> Result<&'arena LexerAtomContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._lexerAtom(-1)
	}

	fn _lexerAtom(&mut self, _invoking_state: i32) -> Result<&'arena LexerAtomContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| LexerAtomContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena LexerAtomContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		match { let _sdp = recog.base.dfa_predict_sync(65, 539, &mut recog.err_handler)?; _sdp } {
			1 =>{
				/*------- Outer Most Alt 1 -------*/
				{
				recog._characterRange(534)?;
				}
			}
		,
			2 =>{
				/*------- Outer Most Alt 2 -------*/
				{
				recog._terminalDef(535)?;
				}
			}
		,
			3 =>{
				/*------- Outer Most Alt 3 -------*/
				{
				recog._notSet(536)?;
				}
			}
		,
			4 =>{
				/*------- Outer Most Alt 4 -------*/
				{
				recog.base.match_token(ANTLRv4Parser_LEXER_CHAR_SET, 537, &mut recog.err_handler)?;
				}
			}
		,
			5 =>{
				/*------- Outer Most Alt 5 -------*/
				{
				recog._wildcard(538)?;
				}
			}

			_ => {}
		}
		})
	}
}
//------------------- atom ----------------
pub type AtomContextAll<'input, 'arena, Tok = CommonToken<'input>> = AtomContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { ANTLRv4ParserNodeKind, AtomContext, AtomContextExt, RULE_atom }

pub trait AtomContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    fn terminalDef(&self) -> Option<&'arena TerminalDefContextAll<'input, 'arena, Tok>>;
    fn ruleref(&self) -> Option<&'arena RulerefContextAll<'input, 'arena, Tok>>;
    fn notSet(&self) -> Option<&'arena NotSetContextAll<'input, 'arena, Tok>>;
    fn wildcard(&self) -> Option<&'arena WildcardContextAll<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> AtomContextAttrs<'input, 'arena, Tok> for AtomContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    fn terminalDef(&self) -> Option<&'arena TerminalDefContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    fn ruleref(&self) -> Option<&'arena RulerefContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    fn notSet(&self) -> Option<&'arena NotSetContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    fn wildcard(&self) -> Option<&'arena WildcardContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
}

impl<'input, 'arena, Input, TF> ANTLRv4Parser<'input, 'arena, Input, TF>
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
		    ANTLRv4Parser_TOKEN_REF |ANTLRv4Parser_STRING_LITERAL  => {
		        /*------- Outer Most Alt 1 -------*/
		        {
		        recog._terminalDef(541)?;
		        }}
		    ANTLRv4Parser_RULE_REF  => {
		        /*------- Outer Most Alt 2 -------*/
		        {
		        recog._ruleref(542)?;
		        }}
		    ANTLRv4Parser_NOT  => {
		        /*------- Outer Most Alt 3 -------*/
		        {
		        recog._notSet(543)?;
		        }}
		    ANTLRv4Parser_DOT  => {
		        /*------- Outer Most Alt 4 -------*/
		        {
		        recog._wildcard(544)?;
		        }}
			_ => {
				recog.base.sync_or_no_alt(545, &mut recog.err_handler)?;
				continue
			}
		}
		break
		}
		})
	}
}
//------------------- wildcard ----------------
pub type WildcardContextAll<'input, 'arena, Tok = CommonToken<'input>> = WildcardContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { ANTLRv4ParserNodeKind, WildcardContext, WildcardContextExt, RULE_wildcard }

pub trait WildcardContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    /// Retrieves first TerminalNode corresponding to token DOT
    /// Returns `None` if there is no child corresponding to token DOT
    fn DOT(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    fn elementOptions(&self) -> Option<&'arena ElementOptionsContextAll<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> WildcardContextAttrs<'input, 'arena, Tok> for WildcardContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    /// Retrieves first TerminalNode corresponding to token DOT
    /// Returns `None` if there is no child corresponding to token DOT
    fn DOT(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_DOT, 0)
    }
    fn elementOptions(&self) -> Option<&'arena ElementOptionsContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
}

impl<'input, 'arena, Input, TF> ANTLRv4Parser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn wildcard(&mut self,) -> Result<&'arena WildcardContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._wildcard(-1)
	}

	fn _wildcard(&mut self, _invoking_state: i32) -> Result<&'arena WildcardContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| WildcardContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena WildcardContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		/*------- Outer Most Alt 1 -------*/
		{
		recog.base.match_token(ANTLRv4Parser_DOT, 547, &mut recog.err_handler)?;
		_la = recog.base.input.la(1);
		if _la==ANTLRv4Parser_LT {
			{
			recog._elementOptions(548)?;
			}
		}

		}
		})
	}
}
//------------------- notSet ----------------
pub type NotSetContextAll<'input, 'arena, Tok = CommonToken<'input>> = NotSetContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { ANTLRv4ParserNodeKind, NotSetContext, NotSetContextExt, RULE_notSet }

pub trait NotSetContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    /// Retrieves first TerminalNode corresponding to token NOT
    /// Returns `None` if there is no child corresponding to token NOT
    fn NOT(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    fn setElement(&self) -> Option<&'arena SetElementContextAll<'input, 'arena, Tok>>;
    fn blockSet(&self) -> Option<&'arena BlockSetContextAll<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> NotSetContextAttrs<'input, 'arena, Tok> for NotSetContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    /// Retrieves first TerminalNode corresponding to token NOT
    /// Returns `None` if there is no child corresponding to token NOT
    fn NOT(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_NOT, 0)
    }
    fn setElement(&self) -> Option<&'arena SetElementContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    fn blockSet(&self) -> Option<&'arena BlockSetContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
}

impl<'input, 'arena, Input, TF> ANTLRv4Parser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn notSet(&mut self,) -> Result<&'arena NotSetContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._notSet(-1)
	}

	fn _notSet(&mut self, _invoking_state: i32) -> Result<&'arena NotSetContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::check_thread_stack!(self._notSet(_invoking_state));
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| NotSetContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena NotSetContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		match { let _sdp = recog.base.dfa_predict_sync(68, 555, &mut recog.err_handler)?; _sdp } {
			1 =>{
				/*------- Outer Most Alt 1 -------*/
				{
				recog.base.match_token(ANTLRv4Parser_NOT, 551, &mut recog.err_handler)?;
				recog._setElement(552)?;
				}
			}
		,
			2 =>{
				/*------- Outer Most Alt 2 -------*/
				{
				recog.base.match_token(ANTLRv4Parser_NOT, 553, &mut recog.err_handler)?;
				recog._blockSet(554)?;
				}
			}

			_ => {}
		}
		})
	}
}
//------------------- blockSet ----------------
pub type BlockSetContextAll<'input, 'arena, Tok = CommonToken<'input>> = BlockSetContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { ANTLRv4ParserNodeKind, BlockSetContext, BlockSetContextExt, RULE_blockSet }

pub trait BlockSetContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    /// Retrieves first TerminalNode corresponding to token LPAREN
    /// Returns `None` if there is no child corresponding to token LPAREN
    fn LPAREN(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    fn setElement_all(&self) -> Vec<&'arena SetElementContextAll<'input, 'arena, Tok>>;
    fn setElement(&self, i: usize) -> Option<&'arena SetElementContextAll<'input, 'arena, Tok>>;
    /// Retrieves first TerminalNode corresponding to token RPAREN
    /// Returns `None` if there is no child corresponding to token RPAREN
    fn RPAREN(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    /// Retrieves all `TerminalNode`s corresponding to token OR in current rule
    fn OR_all(&self) -> Vec<&'arena TerminalNode<'input, 'arena, Tok>>;
    /// Retrieves 'i'th TerminalNode corresponding to token OR, starting from 0.
    /// Returns `None` if number of children corresponding to token OR is less than or equal to `i`.
    fn OR(&self, i: usize) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> BlockSetContextAttrs<'input, 'arena, Tok> for BlockSetContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    /// Retrieves first TerminalNode corresponding to token LPAREN
    /// Returns `None` if there is no child corresponding to token LPAREN
    fn LPAREN(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_LPAREN, 0)
    }
    fn setElement_all(&self) -> Vec<&'arena SetElementContextAll<'input, 'arena, Tok>> {
        self.children_of_type().collect()
    }
    fn setElement(&self, i: usize) -> Option<&'arena SetElementContextAll<'input, 'arena, Tok>> {
        self.child_of_type(i)
    }
    /// Retrieves first TerminalNode corresponding to token RPAREN
    /// Returns `None` if there is no child corresponding to token RPAREN
    fn RPAREN(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_RPAREN, 0)
    }
    /// Retrieves all `TerminalNode`s corresponding to token OR in current rule
    fn OR_all(&self) -> Vec<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.tokens_of_type(ANTLRv4Parser_OR).collect()
    }
    /// Retrieves 'i'th TerminalNode corresponding to token OR, starting from 0.
    /// Returns `None` if number of children corresponding to token OR is less than or equal to `i`.
    fn OR(&self, i: usize) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_OR, i)
    }
}

impl<'input, 'arena, Input, TF> ANTLRv4Parser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn blockSet(&mut self,) -> Result<&'arena BlockSetContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._blockSet(-1)
	}

	fn _blockSet(&mut self, _invoking_state: i32) -> Result<&'arena BlockSetContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| BlockSetContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena BlockSetContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		/*------- Outer Most Alt 1 -------*/
		{
		recog.base.match_token(ANTLRv4Parser_LPAREN, 557, &mut recog.err_handler)?;
		recog._setElement(558)?;
		_la = recog.base.input.la(1);
		while !(_la==ANTLRv4Parser_OR) && !(_la==ANTLRv4Parser_RPAREN) && recog.err_handler.sync(&mut recog.base, 563)? {
			_la = recog.base.input.la(1);
		}
		while _la==ANTLRv4Parser_OR {
			{
			{
			recog.base.match_token(ANTLRv4Parser_OR, 559, &mut recog.err_handler)?;
			recog._setElement(560)?;
			}
			}
			_la = recog.base.input.la(1);
			while !(_la==ANTLRv4Parser_OR) && !(_la==ANTLRv4Parser_RPAREN) && recog.err_handler.sync(&mut recog.base, 565)? {
				_la = recog.base.input.la(1);
			}
		}
		recog.base.match_token(ANTLRv4Parser_RPAREN, 566, &mut recog.err_handler)?;
		}
		})
	}
}
//------------------- setElement ----------------
pub type SetElementContextAll<'input, 'arena, Tok = CommonToken<'input>> = SetElementContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { ANTLRv4ParserNodeKind, SetElementContext, SetElementContextExt, RULE_setElement }

pub trait SetElementContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    /// Retrieves first TerminalNode corresponding to token TOKEN_REF
    /// Returns `None` if there is no child corresponding to token TOKEN_REF
    fn TOKEN_REF(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    fn elementOptions(&self) -> Option<&'arena ElementOptionsContextAll<'input, 'arena, Tok>>;
    /// Retrieves first TerminalNode corresponding to token STRING_LITERAL
    /// Returns `None` if there is no child corresponding to token STRING_LITERAL
    fn STRING_LITERAL(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    fn characterRange(&self) -> Option<&'arena CharacterRangeContextAll<'input, 'arena, Tok>>;
    /// Retrieves first TerminalNode corresponding to token LEXER_CHAR_SET
    /// Returns `None` if there is no child corresponding to token LEXER_CHAR_SET
    fn LEXER_CHAR_SET(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> SetElementContextAttrs<'input, 'arena, Tok> for SetElementContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    /// Retrieves first TerminalNode corresponding to token TOKEN_REF
    /// Returns `None` if there is no child corresponding to token TOKEN_REF
    fn TOKEN_REF(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_TOKEN_REF, 0)
    }
    fn elementOptions(&self) -> Option<&'arena ElementOptionsContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    /// Retrieves first TerminalNode corresponding to token STRING_LITERAL
    /// Returns `None` if there is no child corresponding to token STRING_LITERAL
    fn STRING_LITERAL(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_STRING_LITERAL, 0)
    }
    fn characterRange(&self) -> Option<&'arena CharacterRangeContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    /// Retrieves first TerminalNode corresponding to token LEXER_CHAR_SET
    /// Returns `None` if there is no child corresponding to token LEXER_CHAR_SET
    fn LEXER_CHAR_SET(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_LEXER_CHAR_SET, 0)
    }
}

impl<'input, 'arena, Input, TF> ANTLRv4Parser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn setElement(&mut self,) -> Result<&'arena SetElementContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._setElement(-1)
	}

	fn _setElement(&mut self, _invoking_state: i32) -> Result<&'arena SetElementContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| SetElementContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena SetElementContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		match { let _sdp = recog.base.dfa_predict_sync(72, 578, &mut recog.err_handler)?; _sdp } {
			1 =>{
				/*------- Outer Most Alt 1 -------*/
				{
				recog.base.match_token(ANTLRv4Parser_TOKEN_REF, 568, &mut recog.err_handler)?;
				_la = recog.base.input.la(1);
				if _la==ANTLRv4Parser_LT {
					{
					recog._elementOptions(569)?;
					}
				}

				}
			}
		,
			2 =>{
				/*------- Outer Most Alt 2 -------*/
				{
				recog.base.match_token(ANTLRv4Parser_STRING_LITERAL, 572, &mut recog.err_handler)?;
				_la = recog.base.input.la(1);
				if _la==ANTLRv4Parser_LT {
					{
					recog._elementOptions(573)?;
					}
				}

				}
			}
		,
			3 =>{
				/*------- Outer Most Alt 3 -------*/
				{
				recog._characterRange(576)?;
				}
			}
		,
			4 =>{
				/*------- Outer Most Alt 4 -------*/
				{
				recog.base.match_token(ANTLRv4Parser_LEXER_CHAR_SET, 577, &mut recog.err_handler)?;
				}
			}

			_ => {}
		}
		})
	}
}
//------------------- block ----------------
pub type BlockContextAll<'input, 'arena, Tok = CommonToken<'input>> = BlockContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { ANTLRv4ParserNodeKind, BlockContext, BlockContextExt, RULE_block }

pub trait BlockContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    /// Retrieves first TerminalNode corresponding to token LPAREN
    /// Returns `None` if there is no child corresponding to token LPAREN
    fn LPAREN(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    fn altList(&self) -> Option<&'arena AltListContextAll<'input, 'arena, Tok>>;
    /// Retrieves first TerminalNode corresponding to token RPAREN
    /// Returns `None` if there is no child corresponding to token RPAREN
    fn RPAREN(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    /// Retrieves first TerminalNode corresponding to token COLON
    /// Returns `None` if there is no child corresponding to token COLON
    fn COLON(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    fn optionsSpec(&self) -> Option<&'arena OptionsSpecContextAll<'input, 'arena, Tok>>;
    fn ruleAction_all(&self) -> Vec<&'arena RuleActionContextAll<'input, 'arena, Tok>>;
    fn ruleAction(&self, i: usize) -> Option<&'arena RuleActionContextAll<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> BlockContextAttrs<'input, 'arena, Tok> for BlockContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    /// Retrieves first TerminalNode corresponding to token LPAREN
    /// Returns `None` if there is no child corresponding to token LPAREN
    fn LPAREN(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_LPAREN, 0)
    }
    fn altList(&self) -> Option<&'arena AltListContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    /// Retrieves first TerminalNode corresponding to token RPAREN
    /// Returns `None` if there is no child corresponding to token RPAREN
    fn RPAREN(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_RPAREN, 0)
    }
    /// Retrieves first TerminalNode corresponding to token COLON
    /// Returns `None` if there is no child corresponding to token COLON
    fn COLON(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_COLON, 0)
    }
    fn optionsSpec(&self) -> Option<&'arena OptionsSpecContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    fn ruleAction_all(&self) -> Vec<&'arena RuleActionContextAll<'input, 'arena, Tok>> {
        self.children_of_type().collect()
    }
    fn ruleAction(&self, i: usize) -> Option<&'arena RuleActionContextAll<'input, 'arena, Tok>> {
        self.child_of_type(i)
    }
}

impl<'input, 'arena, Input, TF> ANTLRv4Parser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn block(&mut self,) -> Result<&'arena BlockContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._block(-1)
	}

	fn _block(&mut self, _invoking_state: i32) -> Result<&'arena BlockContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| BlockContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena BlockContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		/*------- Outer Most Alt 1 -------*/
		{
		recog.base.match_token(ANTLRv4Parser_LPAREN, 580, &mut recog.err_handler)?;
		_la = recog.base.input.la(1);
		while !(_la==ANTLRv4Parser_OPTIONS || _la==ANTLRv4Parser_COLON || _la==ANTLRv4Parser_AT) && !((((_la) & !0x3f) == 0 && ((1u64 << _la) & 2310) != 0) || ((((_la - 33)) & !0x3f) == 0 && ((1u64 << (_la - 33)) & 149523) != 0)) && recog.err_handler.sync(&mut recog.base, 591)? {
			_la = recog.base.input.la(1);
		}
		if _la==ANTLRv4Parser_OPTIONS || _la==ANTLRv4Parser_COLON || _la==ANTLRv4Parser_AT {
			{
			_la = recog.base.input.la(1);
			while !(_la==ANTLRv4Parser_OPTIONS) && !(_la==ANTLRv4Parser_COLON || _la==ANTLRv4Parser_AT) && recog.err_handler.sync(&mut recog.base, 582)? {
				_la = recog.base.input.la(1);
			}
			if _la==ANTLRv4Parser_OPTIONS {
				{
				recog._optionsSpec(581)?;
				}
			}

			_la = recog.base.input.la(1);
			while !(_la==ANTLRv4Parser_AT) && !(_la==ANTLRv4Parser_COLON) && recog.err_handler.sync(&mut recog.base, 587)? {
				_la = recog.base.input.la(1);
			}
			while _la==ANTLRv4Parser_AT {
				{
				{
				recog._ruleAction(584)?;
				}
				}
				_la = recog.base.input.la(1);
				while !(_la==ANTLRv4Parser_AT) && !(_la==ANTLRv4Parser_COLON) && recog.err_handler.sync(&mut recog.base, 589)? {
					_la = recog.base.input.la(1);
				}
			}
			recog.base.match_token(ANTLRv4Parser_COLON, 590, &mut recog.err_handler)?;
			}
		}

		recog._altList(593)?;
		recog.base.match_token(ANTLRv4Parser_RPAREN, 594, &mut recog.err_handler)?;
		}
		})
	}
}
//------------------- ruleref ----------------
pub type RulerefContextAll<'input, 'arena, Tok = CommonToken<'input>> = RulerefContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { ANTLRv4ParserNodeKind, RulerefContext, RulerefContextExt, RULE_ruleref }

pub trait RulerefContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    /// Retrieves first TerminalNode corresponding to token RULE_REF
    /// Returns `None` if there is no child corresponding to token RULE_REF
    fn RULE_REF(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    fn argActionBlock(&self) -> Option<&'arena ArgActionBlockContextAll<'input, 'arena, Tok>>;
    fn elementOptions(&self) -> Option<&'arena ElementOptionsContextAll<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> RulerefContextAttrs<'input, 'arena, Tok> for RulerefContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    /// Retrieves first TerminalNode corresponding to token RULE_REF
    /// Returns `None` if there is no child corresponding to token RULE_REF
    fn RULE_REF(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_RULE_REF, 0)
    }
    fn argActionBlock(&self) -> Option<&'arena ArgActionBlockContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    fn elementOptions(&self) -> Option<&'arena ElementOptionsContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
}

impl<'input, 'arena, Input, TF> ANTLRv4Parser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn ruleref(&mut self,) -> Result<&'arena RulerefContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._ruleref(-1)
	}

	fn _ruleref(&mut self, _invoking_state: i32) -> Result<&'arena RulerefContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| RulerefContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena RulerefContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		/*------- Outer Most Alt 1 -------*/
		{
		recog.base.match_token(ANTLRv4Parser_RULE_REF, 596, &mut recog.err_handler)?;
		_la = recog.base.input.la(1);
		if _la==ANTLRv4Parser_BEGIN_ARGUMENT {
			{
			recog._argActionBlock(597)?;
			}
		}

		_la = recog.base.input.la(1);
		if _la==ANTLRv4Parser_LT {
			{
			recog._elementOptions(600)?;
			}
		}

		}
		})
	}
}
//------------------- characterRange ----------------
pub type CharacterRangeContextAll<'input, 'arena, Tok = CommonToken<'input>> = CharacterRangeContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { ANTLRv4ParserNodeKind, CharacterRangeContext, CharacterRangeContextExt, RULE_characterRange }

pub trait CharacterRangeContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    /// Retrieves all `TerminalNode`s corresponding to token STRING_LITERAL in current rule
    fn STRING_LITERAL_all(&self) -> Vec<&'arena TerminalNode<'input, 'arena, Tok>>;
    /// Retrieves 'i'th TerminalNode corresponding to token STRING_LITERAL, starting from 0.
    /// Returns `None` if number of children corresponding to token STRING_LITERAL is less than or equal to `i`.
    fn STRING_LITERAL(&self, i: usize) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    /// Retrieves first TerminalNode corresponding to token RANGE
    /// Returns `None` if there is no child corresponding to token RANGE
    fn RANGE(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> CharacterRangeContextAttrs<'input, 'arena, Tok> for CharacterRangeContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    /// Retrieves all `TerminalNode`s corresponding to token STRING_LITERAL in current rule
    fn STRING_LITERAL_all(&self) -> Vec<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.tokens_of_type(ANTLRv4Parser_STRING_LITERAL).collect()
    }
    /// Retrieves 'i'th TerminalNode corresponding to token STRING_LITERAL, starting from 0.
    /// Returns `None` if number of children corresponding to token STRING_LITERAL is less than or equal to `i`.
    fn STRING_LITERAL(&self, i: usize) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_STRING_LITERAL, i)
    }
    /// Retrieves first TerminalNode corresponding to token RANGE
    /// Returns `None` if there is no child corresponding to token RANGE
    fn RANGE(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_RANGE, 0)
    }
}

impl<'input, 'arena, Input, TF> ANTLRv4Parser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn characterRange(&mut self,) -> Result<&'arena CharacterRangeContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._characterRange(-1)
	}

	fn _characterRange(&mut self, _invoking_state: i32) -> Result<&'arena CharacterRangeContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| CharacterRangeContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena CharacterRangeContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		/*------- Outer Most Alt 1 -------*/
		{
		recog.base.match_token(ANTLRv4Parser_STRING_LITERAL, 603, &mut recog.err_handler)?;
		recog.base.match_token(ANTLRv4Parser_RANGE, 604, &mut recog.err_handler)?;
		recog.base.match_token(ANTLRv4Parser_STRING_LITERAL, 605, &mut recog.err_handler)?;
		}
		})
	}
}
//------------------- terminalDef ----------------
pub type TerminalDefContextAll<'input, 'arena, Tok = CommonToken<'input>> = TerminalDefContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { ANTLRv4ParserNodeKind, TerminalDefContext, TerminalDefContextExt, RULE_terminalDef }

pub trait TerminalDefContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    /// Retrieves first TerminalNode corresponding to token TOKEN_REF
    /// Returns `None` if there is no child corresponding to token TOKEN_REF
    fn TOKEN_REF(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    fn elementOptions(&self) -> Option<&'arena ElementOptionsContextAll<'input, 'arena, Tok>>;
    /// Retrieves first TerminalNode corresponding to token STRING_LITERAL
    /// Returns `None` if there is no child corresponding to token STRING_LITERAL
    fn STRING_LITERAL(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> TerminalDefContextAttrs<'input, 'arena, Tok> for TerminalDefContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    /// Retrieves first TerminalNode corresponding to token TOKEN_REF
    /// Returns `None` if there is no child corresponding to token TOKEN_REF
    fn TOKEN_REF(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_TOKEN_REF, 0)
    }
    fn elementOptions(&self) -> Option<&'arena ElementOptionsContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    /// Retrieves first TerminalNode corresponding to token STRING_LITERAL
    /// Returns `None` if there is no child corresponding to token STRING_LITERAL
    fn STRING_LITERAL(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_STRING_LITERAL, 0)
    }
}

impl<'input, 'arena, Input, TF> ANTLRv4Parser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn terminalDef(&mut self,) -> Result<&'arena TerminalDefContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._terminalDef(-1)
	}

	fn _terminalDef(&mut self, _invoking_state: i32) -> Result<&'arena TerminalDefContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| TerminalDefContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena TerminalDefContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		loop {
		match recog.base.input.la(1) {
		    ANTLRv4Parser_TOKEN_REF  => {
		        /*------- Outer Most Alt 1 -------*/
		        {
		        recog.base.match_token(ANTLRv4Parser_TOKEN_REF, 607, &mut recog.err_handler)?;
		        _la = recog.base.input.la(1);
		        if _la==ANTLRv4Parser_LT {
		        	{
		        	recog._elementOptions(608)?;
		        	}
		        }

		        }}
		    ANTLRv4Parser_STRING_LITERAL  => {
		        /*------- Outer Most Alt 2 -------*/
		        {
		        recog.base.match_token(ANTLRv4Parser_STRING_LITERAL, 611, &mut recog.err_handler)?;
		        _la = recog.base.input.la(1);
		        if _la==ANTLRv4Parser_LT {
		        	{
		        	recog._elementOptions(612)?;
		        	}
		        }

		        }}
			_ => {
				recog.base.sync_or_no_alt(615, &mut recog.err_handler)?;
				continue
			}
		}
		break
		}
		})
	}
}
//------------------- elementOptions ----------------
pub type ElementOptionsContextAll<'input, 'arena, Tok = CommonToken<'input>> = ElementOptionsContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { ANTLRv4ParserNodeKind, ElementOptionsContext, ElementOptionsContextExt, RULE_elementOptions }

pub trait ElementOptionsContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    /// Retrieves first TerminalNode corresponding to token LT
    /// Returns `None` if there is no child corresponding to token LT
    fn LT(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    fn elementOption_all(&self) -> Vec<&'arena ElementOptionContextAll<'input, 'arena, Tok>>;
    fn elementOption(&self, i: usize) -> Option<&'arena ElementOptionContextAll<'input, 'arena, Tok>>;
    /// Retrieves first TerminalNode corresponding to token GT
    /// Returns `None` if there is no child corresponding to token GT
    fn GT(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    /// Retrieves all `TerminalNode`s corresponding to token COMMA in current rule
    fn COMMA_all(&self) -> Vec<&'arena TerminalNode<'input, 'arena, Tok>>;
    /// Retrieves 'i'th TerminalNode corresponding to token COMMA, starting from 0.
    /// Returns `None` if number of children corresponding to token COMMA is less than or equal to `i`.
    fn COMMA(&self, i: usize) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> ElementOptionsContextAttrs<'input, 'arena, Tok> for ElementOptionsContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    /// Retrieves first TerminalNode corresponding to token LT
    /// Returns `None` if there is no child corresponding to token LT
    fn LT(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_LT, 0)
    }
    fn elementOption_all(&self) -> Vec<&'arena ElementOptionContextAll<'input, 'arena, Tok>> {
        self.children_of_type().collect()
    }
    fn elementOption(&self, i: usize) -> Option<&'arena ElementOptionContextAll<'input, 'arena, Tok>> {
        self.child_of_type(i)
    }
    /// Retrieves first TerminalNode corresponding to token GT
    /// Returns `None` if there is no child corresponding to token GT
    fn GT(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_GT, 0)
    }
    /// Retrieves all `TerminalNode`s corresponding to token COMMA in current rule
    fn COMMA_all(&self) -> Vec<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.tokens_of_type(ANTLRv4Parser_COMMA).collect()
    }
    /// Retrieves 'i'th TerminalNode corresponding to token COMMA, starting from 0.
    /// Returns `None` if number of children corresponding to token COMMA is less than or equal to `i`.
    fn COMMA(&self, i: usize) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_COMMA, i)
    }
}

impl<'input, 'arena, Input, TF> ANTLRv4Parser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn elementOptions(&mut self,) -> Result<&'arena ElementOptionsContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._elementOptions(-1)
	}

	fn _elementOptions(&mut self, _invoking_state: i32) -> Result<&'arena ElementOptionsContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::check_thread_stack!(self._elementOptions(_invoking_state));
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| ElementOptionsContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena ElementOptionsContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		/*------- Outer Most Alt 1 -------*/
		{
		recog.base.match_token(ANTLRv4Parser_LT, 617, &mut recog.err_handler)?;
		recog._elementOption(618)?;
		_la = recog.base.input.la(1);
		while !(_la==ANTLRv4Parser_COMMA) && !(_la==ANTLRv4Parser_GT) && recog.err_handler.sync(&mut recog.base, 623)? {
			_la = recog.base.input.la(1);
		}
		while _la==ANTLRv4Parser_COMMA {
			{
			{
			recog.base.match_token(ANTLRv4Parser_COMMA, 619, &mut recog.err_handler)?;
			recog._elementOption(620)?;
			}
			}
			_la = recog.base.input.la(1);
			while !(_la==ANTLRv4Parser_COMMA) && !(_la==ANTLRv4Parser_GT) && recog.err_handler.sync(&mut recog.base, 625)? {
				_la = recog.base.input.la(1);
			}
		}
		recog.base.match_token(ANTLRv4Parser_GT, 626, &mut recog.err_handler)?;
		}
		})
	}
}
//------------------- elementOption ----------------
pub type ElementOptionContextAll<'input, 'arena, Tok = CommonToken<'input>> = ElementOptionContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { ANTLRv4ParserNodeKind, ElementOptionContext, ElementOptionContextExt, RULE_elementOption }

pub trait ElementOptionContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    fn qualifiedIdentifier(&self) -> Option<&'arena QualifiedIdentifierContextAll<'input, 'arena, Tok>>;
    fn identifier(&self) -> Option<&'arena IdentifierContextAll<'input, 'arena, Tok>>;
    /// Retrieves first TerminalNode corresponding to token ASSIGN
    /// Returns `None` if there is no child corresponding to token ASSIGN
    fn ASSIGN(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    /// Retrieves first TerminalNode corresponding to token STRING_LITERAL
    /// Returns `None` if there is no child corresponding to token STRING_LITERAL
    fn STRING_LITERAL(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    /// Retrieves first TerminalNode corresponding to token INT
    /// Returns `None` if there is no child corresponding to token INT
    fn INT(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> ElementOptionContextAttrs<'input, 'arena, Tok> for ElementOptionContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    fn qualifiedIdentifier(&self) -> Option<&'arena QualifiedIdentifierContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    fn identifier(&self) -> Option<&'arena IdentifierContextAll<'input, 'arena, Tok>> {
        self.child_of_type(0)
    }
    /// Retrieves first TerminalNode corresponding to token ASSIGN
    /// Returns `None` if there is no child corresponding to token ASSIGN
    fn ASSIGN(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_ASSIGN, 0)
    }
    /// Retrieves first TerminalNode corresponding to token STRING_LITERAL
    /// Returns `None` if there is no child corresponding to token STRING_LITERAL
    fn STRING_LITERAL(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_STRING_LITERAL, 0)
    }
    /// Retrieves first TerminalNode corresponding to token INT
    /// Returns `None` if there is no child corresponding to token INT
    fn INT(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_INT, 0)
    }
}

impl<'input, 'arena, Input, TF> ANTLRv4Parser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn elementOption(&mut self,) -> Result<&'arena ElementOptionContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._elementOption(-1)
	}

	fn _elementOption(&mut self, _invoking_state: i32) -> Result<&'arena ElementOptionContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| ElementOptionContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena ElementOptionContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		match { let _sdp = recog.base.dfa_predict_sync(83, 636, &mut recog.err_handler)?; _sdp } {
			1 =>{
				/*------- Outer Most Alt 1 -------*/
				{
				recog._qualifiedIdentifier(628)?;
				}
			}
		,
			2 =>{
				/*------- Outer Most Alt 2 -------*/
				{
				recog._identifier(629)?;
				recog.base.match_token(ANTLRv4Parser_ASSIGN, 630, &mut recog.err_handler)?;
				loop {
				match recog.base.input.la(1) {
				    ANTLRv4Parser_TOKEN_REF |ANTLRv4Parser_RULE_REF  => {
				        {
				        recog._qualifiedIdentifier(631)?;
				        }}
				    ANTLRv4Parser_STRING_LITERAL  => {
				        {
				        recog.base.match_token(ANTLRv4Parser_STRING_LITERAL, 632, &mut recog.err_handler)?;
				        }}
				    ANTLRv4Parser_INT  => {
				        {
				        recog.base.match_token(ANTLRv4Parser_INT, 633, &mut recog.err_handler)?;
				        }}
					_ => {
						recog.base.sync_or_no_alt(634, &mut recog.err_handler)?;
						continue
					}
				}
				break
				}
				}
			}

			_ => {}
		}
		})
	}
}
//------------------- identifier ----------------
pub type IdentifierContextAll<'input, 'arena, Tok = CommonToken<'input>> = IdentifierContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { ANTLRv4ParserNodeKind, IdentifierContext, IdentifierContextExt, RULE_identifier }

pub trait IdentifierContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    /// Retrieves first TerminalNode corresponding to token RULE_REF
    /// Returns `None` if there is no child corresponding to token RULE_REF
    fn RULE_REF(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
    /// Retrieves first TerminalNode corresponding to token TOKEN_REF
    /// Returns `None` if there is no child corresponding to token TOKEN_REF
    fn TOKEN_REF(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> IdentifierContextAttrs<'input, 'arena, Tok> for IdentifierContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    /// Retrieves first TerminalNode corresponding to token RULE_REF
    /// Returns `None` if there is no child corresponding to token RULE_REF
    fn RULE_REF(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_RULE_REF, 0)
    }
    /// Retrieves first TerminalNode corresponding to token TOKEN_REF
    /// Returns `None` if there is no child corresponding to token TOKEN_REF
    fn TOKEN_REF(&self) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_TOKEN_REF, 0)
    }
}

impl<'input, 'arena, Input, TF> ANTLRv4Parser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn identifier(&mut self,) -> Result<&'arena IdentifierContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._identifier(-1)
	}

	fn _identifier(&mut self, _invoking_state: i32) -> Result<&'arena IdentifierContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| IdentifierContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena IdentifierContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		/*------- Outer Most Alt 1 -------*/
		{
		_la = recog.base.input.la(1);
		if { !(_la==ANTLRv4Parser_TOKEN_REF || _la==ANTLRv4Parser_RULE_REF) } {
			recog.err_handler.recover_inline(&mut recog.base, 638)?;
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
//------------------- qualifiedIdentifier ----------------
pub type QualifiedIdentifierContextAll<'input, 'arena, Tok = CommonToken<'input>> = QualifiedIdentifierContext<'input, 'arena, Tok>;

dbt_antlr_runtime::impl_ctx! { ANTLRv4ParserNodeKind, QualifiedIdentifierContext, QualifiedIdentifierContextExt, RULE_qualifiedIdentifier }

pub trait QualifiedIdentifierContextAttrs<'input, 'arena, Tok>: ParserRuleContext<'input, 'arena>
where
    'input: 'arena,
    Tok: Token + 'input,
{
    fn identifier_all(&self) -> Vec<&'arena IdentifierContextAll<'input, 'arena, Tok>>;
    fn identifier(&self, i: usize) -> Option<&'arena IdentifierContextAll<'input, 'arena, Tok>>;
    /// Retrieves all `TerminalNode`s corresponding to token DOT in current rule
    fn DOT_all(&self) -> Vec<&'arena TerminalNode<'input, 'arena, Tok>>;
    /// Retrieves 'i'th TerminalNode corresponding to token DOT, starting from 0.
    /// Returns `None` if number of children corresponding to token DOT is less than or equal to `i`.
    fn DOT(&self, i: usize) -> Option<&'arena TerminalNode<'input, 'arena, Tok>>;
}

impl<'input, 'arena, Tok: Token + 'input> QualifiedIdentifierContextAttrs<'input, 'arena, Tok> for QualifiedIdentifierContext<'input, 'arena, Tok>
where
    'input: 'arena,
{
    fn identifier_all(&self) -> Vec<&'arena IdentifierContextAll<'input, 'arena, Tok>> {
        self.children_of_type().collect()
    }
    fn identifier(&self, i: usize) -> Option<&'arena IdentifierContextAll<'input, 'arena, Tok>> {
        self.child_of_type(i)
    }
    /// Retrieves all `TerminalNode`s corresponding to token DOT in current rule
    fn DOT_all(&self) -> Vec<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.tokens_of_type(ANTLRv4Parser_DOT).collect()
    }
    /// Retrieves 'i'th TerminalNode corresponding to token DOT, starting from 0.
    /// Returns `None` if number of children corresponding to token DOT is less than or equal to `i`.
    fn DOT(&self, i: usize) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.token_of_type(ANTLRv4Parser_DOT, i)
    }
}

impl<'input, 'arena, Input, TF> ANTLRv4Parser<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: TokenStream<'input, 'arena, TF> + 'arena,
{
    #[inline]
	pub fn qualifiedIdentifier(&mut self,) -> Result<&'arena QualifiedIdentifierContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
		self._qualifiedIdentifier(-1)
	}

	fn _qualifiedIdentifier(&mut self, _invoking_state: i32) -> Result<&'arena QualifiedIdentifierContextAll<'input, 'arena, TF::Tok>, ANTLRError> {
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, |_parentctx| QualifiedIdentifierContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena QualifiedIdentifierContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		/*------- Outer Most Alt 1 -------*/
		{
		recog._identifier(640)?;
		_la = recog.base.input.la(1);
		while _la==ANTLRv4Parser_DOT {
			{
			{
			recog.base.match_token(ANTLRv4Parser_DOT, 641, &mut recog.err_handler)?;
			recog._identifier(642)?;
			}
			}
			_la = recog.base.input.la(1);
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
const _serializedATN: &[u8] = b"\
    ATN\x01\x019\x89\x05C\x03U\x02\x11\0\x04\x02\x02(\0\x03\0\x01\x02\
    \x01\0\x04\x04\x04\x04\x04\x04\x04\x04\x04\x04\x04\x04\x04\x04\x04\
    \x04\x04\x04\x04\x04\x04\x04\x04\x04\x04\x04\x04\x04\x04\x04\x04\x04\
    \x04\x04\x04\x04\x04\x04\x04\x04\x04\x04\x04\x04\x04\x04\x04\x04\x04\
    \x04\x04\x04\x04\x04\x04\x04\x04\x04\x04\x04\x04\x04\x04\x04\x04\x04\
    \x02\x01\x8c\x02\x07\"\x02\x01\xa8\x02\x07\"\x02\x01\xb6\x02\x07\"\
    \x02\x01\xc0\x02\x07\"\x02\x01\xc0\x02\x07\"\x02\x01\xd2\x02\x07\"\
    \x02\x01\xec\x02\x07\"\x02\x01\xec\x02\x07\"\x02\x01\x88\x03\x07\"\
    \x02\x01\x88\x03\x07\"\x02\x01\x90\x03\x07\"\x02\x01\x98\x03\x07\"\
    \x02\x01\xaa\x03\x07\"\x02\x01\xbe\x03\x07\"\x02\x01\xbe\x03\x07\"\
    \x02\x01\xbe\x03\x07\"\x02\x01\xcc\x03\x07\"\x02\x01\xe0\x03\x07\"\
    \x02\x01\xe6\x03\x07\"\x02\x01\xe8\x03\x07\"\x02\x01\x9e\x04\x07\"\
    \x02\x01\xa6\x04\x07\"\x02\x01\xaa\x04\x07\"\x02\x01\xb0\x04\x07\"\
    \x02\x01\xb0\x04\x07\"\x02\x01\xb2\x04\x07\"\x02\x01\xc0\x04\x07\"\
    \x02\x01\xc2\x04\x07\"\x02\x01\xc8\x04\x07\"\x02\x01\xcc\x04\x07\"\
    \x02\x01\xcc\x04\x07\"\x02\x01\xcc\x04\x07\"\x02\x01\xd8\x04\x07\"\
    \x02\x01\xe0\x04\x07\"\x02\x01\xf0\x04\x07\"\x02\x01\xf0\x04\x07\"\
    \x02\x01\x86\x05\x07\"\x02\x01\x92\x05\x07\"\x02\x01\xaa\x05\x07\"\
    \x02\x01\xaa\x05\x07\"\x02\x01\xae\x05\x07\"\x02\x01\xc8\x05\x07\"\
    \x02\x01\xcc\x05\x07\"\x02\x01\xd0\x05\x07\"\x02\x01\xd0\x05\x07\"\
    \x02\x01\xee\x05\x07\"\x02\x01\x92\x06\x07\"\x02\x01\x92\x06\x07\"\
    \x02\x01\xb4\x06\x07\"\x02\x01\xb4\x06\x07\"\x02\x01\xbc\x06\x07\"\
    \x02\x01\xc0\x06\x07\"\x02\x01\xd8\x06\x07\"\x02\x01\xe2\x06\x07\"\
    \x02\x01\xea\x06\x07\"\x02\x01\xea\x06\x07\"\x02\x01\xf6\x06\x07\"\
    \x02\x01\xf6\x06\x07\"\x02\x01\x9c\x07\x07\"\x02\x01\x9c\x07\x07\"\
    \x02\x01\xb8\x07\x07\"\x02\x01\xc2\x07\x07\"\x02\x01\xd6\x07\x07\"\
    \x02\x01\xd6\x07\x07\"\x02\x01\xf8\x07\x07\"\x02\x01\xf8\x07\x07\"\
    \x02\x01\xf8\x07\x07!\x83\x01\x03\x01\x08\x01\x03\x03\x04\x05\x02\
    \x01\x01\x08\x01\x06J\x02\x01\x03\x11\x0c\x02\x01\x04\t\x01\x03\x01\
    \x03\x11\x08\x01\x03\x10\x04\x05\x02\x01\x01\x08\x01\x06J\x02\x01\
    \x03\x11\x0c\x02\x01\x04\t\x01\x03\x01\x15\0\x01\x01\xa7\x02!\x02\
    \x13\x02\x01\x13A\x01\x15!\x01\x01\xab\x02!\x02\x15\x12\x01\x05\n\
    \x14\x01\x15\x13\x01\x05\x06\x14\x01\x05\x04\x14C\x02\x03\x01\t\x01\
    \x05\x01\x01\x08\x01\xb5\x02!\x02\x03\x04\x0c\x01\x03\x07\n\x01\x03\
    \t\x08\x01\x03\n\x06\x01\x03\x0c\x04C\x02\x05\x01\t\x01\x07\x01\x05\
    \x01\x03\x01\x01\x08\x01\xbf\x02!\x02\x05\x0c\r\x01\x13\x05\x01\x15!\
    \x01\x01\x04\x05\x02\x01\x05\x08\x01\x06J\x02\x01\x03\x11\x0c\x02\
    \x01\x04\t\x01\x03\x01\x15$\x01\x01\xd1\x02!\x02\x13A\x01\x15(\x01\
    \x13\x06\x01\x01\xd5\x02!\x02\x03A\n\x01\x150\x01\x03A\x04\x05\x02\
    \x01\x03\x08\x01\x06J\x02\x01\x03\x11\x0c\x02\x01\x0c\t\x01\x03\x01\
    \x05\x08\t\x01\x03\x0e\x06\x01\x05\x04\x08C\x02\x04\x01\x15\x01\x05\
    \x01\x03\x01\x01\x08\x01\xeb\x02!\x02\x15\x10\x01\x03\x08\n\x01\x15\
    \x20\x01\x03\x08\x04\x05\x02\x01\x03\x08\x01\x06J\x02\x01\x03\x11\
    \x0c\x02\x01\x04\t\x01\x03\x01\x15!\x01\x01\xfd\x02!\x02\x13A\x01\
    \x15(\x01\x13A\x01\x01\x06\x01\x03A\x04C\x02\x02\x01\t\x01\x01\x08\
    \x01\x87\x03!\x02\x05\x04\x0e\x01\x03\x0b\x04C\x02\x02\x01\x01\x11\
    \x08\x11\x01\x15$\x01\x01\x8f\x03!\x02\x05\x04\x0f\x01\x03\x0b\x04C\
    \x02\x02\x01\x01\x11\x08\x11\x01\x15$\x01\x01\x97\x03!\x02\x03A\n\
    \x01\x15\x20\x01\x03A\x04\x05\x02\x01\x03\x08\x01\x06J\x02\x01\x03\
    \x11\x0c\x02\x01\x06\t\x01\x03\x01\x05\x04\x20C\x02\x02\x01\x01\x11\
    \x08\x01\xa9\x03!\x02\x05\x081\x01\x13\r\x01\x15\x1f\x01\x01\x04C\
    \x02\x02\x01\x05\x11\x08\x11\x01\x13A\x01\x13\x0e\x01\x01\xb7\x03!\
    \x02\x03A\x08\x01\x05\x06\x12\x01\x05\x04\x13C\x02\x03\x01\x05\x01\
    \x03\x01\x01\x08\x01\xbd\x03!\x02\x15\x0c\x01\x01\xbd\x03!\x02\x05\
    \x08\x0b\x01\x05\x048\x05\x02\x01\x01\x08\x01\x06Z\x02\x11\x01\x03\
    \x0c\x02\x01\x04\t\x01\x03\x01\x156\x01\x01\xcb\x03!\x02\x15\x1d\x01\
    \x13A\x01\x05\x08!\x01\x03!\x04\x05\x02\x01\x01\x08\x01\x06J\x02\x01\
    \x03\x11\x0c\x02\x01\xd7\x03\t\x01\x03!\x02\x03\x12\x04\x05\x02\x01\
    \x01\x08\x01\x06J\x02\x01\x03\x11\x0c\x02\x01\xdf\x03\t\x01\x03!\x02\
    \x03\x13\x06\x01\x03!\x04C\x02\x02\x01\x03\x01\x01\x08\x01\xe5\x03!\
    \x02\x03\x1c\x04C\x02\x02\x01\x01\x11\x08\x11\x01\x05\x04\x03\x01\
    \x03\x0f\x04C\x02\x02\x01\x01\x11\x08\x01\x04\x01\x03\x18\x04C\x02\
    \x02\x01\x01\x11\x08\x01\x04\x01\x03\x19\x04C\x02\x02\x01\x01\x11\
    \x08\x01\x04\x01\x03\x1a\x04C\x02\x02\x01\x01\x11\x08\x01\x08\x01\
    \x03\x17\x04\x05\x02\x01\x01\x08\x01\x06J\x02\x01\x03\x11\x0c\x02\
    \x01\x04\t\x01\x03\x01\x15\x1e\x01\x13\x1e\x01\x15!\x01\x13\x14\x01\
    \x01\x97\x04!\x02\x03\x15\x04\x05\x02\x01\x01\x08\x01\x06J\x02\x01\
    \x03\x11\x0c\x02\x01\x06\t\x01\x03\x01\x03\x16\x04C\x02\x02\x01\x01\
    \x11\x08\x01\xa5\x04!\x02\x15\x1b\x01\x13\x0f\x01\x13\x0e\x01\x01\
    \xa9\x04!\x02\x15\x1c\x01\x13\x0e\x01\x01\xab\x04!\x02\x03\x04\x06\
    \x01\x03\x1b\x04C\x02\x02\x01\x03\x01\x01\x08\x01\xaf\x04!\x02\x15\
    \x18\x01\x13\x0f\x01\x01\xb1\x04!\x02\x15\x1a\x01\x03B\n\x01\x15\x20\
    \x01\x03B\x04\x05\x02\x01\x03\x08\x01\x06J\x02\x01\x03\x11\x0c\x02\
    \x01\xbd\x04\t\x01\x03!\x02\x15\x19\x01\x13\x0f\x01\x01\xc1\x04!\x02\
    \x151\x01\x13A\x01\x13\x0e\x01\x01\xc5\x04!\x02\x03\x1d\x04\x04\x02\
    \x01\x01\x08\x11K\x02\x01\x03\x11\x0c\x01\x01\xcb\x04!\x02\x17\0\x01\
    \x01\xcb\x04!\x02\x13\x1f\x01\x01\xcb\x04!\x02\x03\x20\n\x01\x15-\
    \x01\x03\x20\x04\x05\x02\x01\x03\x08\x01\x06J\x02\x01\x03\x11\x0c\
    \x02\x01\xd5\x04\t\x01\x03!\x02\x03-\x06\x01\x152\x01\x03A\x04C\x02\
    \x02\x01\x03\x11\x08\x01\xdd\x04!\x02\x05\x04\x11C\x02\x02\x01\x01\
    \x11\x08\x11\x01\x05\x04\x02\x01\x03\x04\x04C\x02\x02\x01\x01\x11\
    \x08\x11\x01\x15\x1e\x01\x13\"\x01\x15!\x01\x01\xef\x04!\x02\x13#\
    \x01\x01\xef\x04!\x02\x03$\n\x01\x15-\x01\x03$\x04\x05\x02\x01\x03\
    \x08\x01\x06J\x02\x01\x03\x11\x0c\x02\x01\xf9\x04\t\x01\x03!\x02\x03\
    %\x04\x01\x03(\x04C\x02\x02\x01\x01\x11\x08\x01\x06\x01\x01\x04C\x02\
    \x02\x01\t\x01\x01\x08\x01\x85\x05!\x02\x03&\x04\x04\x02\x01\x01\x08\
    \x11K\x02\x01\x03\x11\x0c\x01\x01\x06\x01\x01\x04C\x02\x02\x01\t\x01\
    \x01\x08\x01\x91\x05!\x02\x035\x04\x01\x034\x04C\x02\x02\x01\x01\x11\
    \x08\x01\x14\x01\x03'\x04\x01\x034\x04C\x02\x02\x01\x01\x11\x08\x01\
    \x0c\x01\x03\x0e\x04\x01\x05\x04)C\x02\x02\x01\x01\x11\x08\x01\x04C\
    \x02\x03\x01\x17\x01\x0f\x01\x07\x08\x01\xa9\x05!\x02\x15\"\x01\x13#\
    \x01\x15#\x01\x01\xad\x05!\x02\x15%\x01\x03)\n\x01\x15\x20\x01\x03)\
    \x04\x05\x02\x01\x03\x08\x01\x06J\x02\x01\x03\x11\x0c\x02\x01\xb9\
    \x05\t\x01\x03!\x02\x13*\x01\x15\"\x01\x13+\x01\x15#\x01\x01\x06\x01\
    \x03*\x04C\x02\x02\x01\x0b\x01\x01\x08\x01\xc7\x05!\x02\x03A\x06\x01\
    \x05\x04\x1dC\x02\x02\x01\x03\x01\x01\x08\x01\xcb\x05!\x02\x03A\x06\
    \x01\x05\x04\x08C\x02\x02\x01\x03\x01\x01\x08\x01\xcf\x05!\x02\x03-\
    \n\x01\x15-\x01\x03-\x04\x05\x02\x01\x03\x08\x01\x06J\x02\x01\x03\
    \x11\x0c\x02\x01\xd9\x05\t\x01\x03!\x02\x03?\x04C\x02\x02\x01\x01\
    \x11\x08\x01\x04\x01\x03.\x04\x04\x02\x01\x01\x08\x11K\x02\x01\x03\
    \x11\x0c\x01\x01\x06\x01\x01\x04C\x02\x02\x01\x0f\x01\x01\x08\x01\
    \xed\x05!\x02\x031\x06\x01\x034\x06\x01\x01\x04C\x02\x02\x01\x03\x01\
    \x01\x08\x01\x1e\x01\x036\x06\x01\x034\x06\x01\x01\x04C\x02\x02\x01\
    \x03\x01\x01\x08\x01\x14\x01\x032\x12\x01\x03\x0e\x04\x01\x05\x04)C\
    \x02\x02\x01\x01\x11\x08\x01\x04\x01\x03/\x04C\x02\x02\x01\x01\x11\
    \x08\x01\x04C\x02\x04\x01#\x01\x19\x01\x0f\x01\r\x08\x01\x91\x06!\
    \x02\x15&\x01\x030\n\x01\x15\x20\x01\x030\x04\x05\x02\x01\x03\x08\
    \x01\x06J\x02\x01\x03\x11\x0c\x02\x01\x04\t\x01\x03\x01\x15'\x01\x01\
    \xa3\x06!\x02\x03@\x12\x01\x13A\x01\x05\x08(\x01\x03\x0e\x08\x01\x05\
    \x06\x08\x01\x05\x04\tC\x02\x03\x01\x05\x01\x03\x01\x01\x08\x01\x04C\
    \x02\x02\x01\x0f\x01\r\x08\x01\xb3\x06!\x02\x13A\x01\x07\x06\x01\x01\
    \x036\x06\x01\x03;\x04C\x02\x02\x01\x03\x01\x01\x08\x01\xbb\x06!\x02\
    \x03;\x04\x01\x033\x04C\x02\x02\x01\x01\x11\x08\x01\xbf\x06!\x02\x13\
    4\x01\x01\xbf\x06!\x02\x05\x04)\x01\x05\x04)C\x02\x02\x01\x01\x11\
    \x08\x01\x14\x01\x05\x04*\x01\x05\x04)C\x02\x02\x01\x01\x11\x08\x01\
    \x0c\x01\x05\x04,\x01\x05\x04)C\x02\x02\x01\x01\x11\x08\x01\x04C\x02\
    \x03\x01\x17\x01\x0f\x01\x07\x08\x01\xd7\x06!\x02\x03=\x0c\x01\x03>\
    \n\x01\x038\x08\x01\x05\x06\x04\x01\x037\x04C\x02\x05\x01\t\x01\x07\
    \x01\x05\x01\x03\x01\x01\x08\x01\xe1\x06!\x02\x03>\n\x01\x03<\x08\
    \x01\x038\x06\x01\x037\x04C\x02\x04\x01\x07\x01\x05\x01\x03\x01\x01\
    \x08\x01\xe9\x06!\x02\x05\x040\x01\x03?\x04C\x02\x02\x01\x01\x11\x08\
    \x01\xed\x06!\x02\x153\x01\x03:\x08\x01\x153\x01\x039\x04C\x02\x02\
    \x01\x07\x01\x03\x08\x01\xf5\x06!\x02\x15\"\x01\x03:\n\x01\x15-\x01\
    \x03:\x04\x05\x02\x01\x03\x08\x01\x06J\x02\x01\x03\x11\x0c\x02\x01\
    \x04\t\x01\x03\x01\x15#\x01\x01\x87\x07!\x02\x05\x04\x02\x01\x03?\
    \x04C\x02\x02\x01\x01\x11\x08\x01\x10\x01\x05\x04\t\x01\x03?\x04C\
    \x02\x02\x01\x01\x11\x08\x01\x08\x01\x03=\x06\x01\x05\x04\x04C\x02\
    \x04\x01\x13\x01\x0b\x01\x03\x01\x01\x08\x01\x9b\x07!\x02\x05\x16\"\
    \x01\x03\x04\x04C\x02\x02\x01\x01\x11\x08\x01\x08\x01\x03\x1b\x04\
    \x05\x02\x01\x01\x08\x01\x06J\x02\x01\x03\x11\x0c\x02\x01\x04\t\x01\
    \x03\x01\x05\x04\x1eC\x02\x02\x01\x11\x11\x08\x11\x01\x13,\x01\x15#\
    \x01\x01\xb7\x07!\x02\x05\x04\x03\x01\x03\x0f\x04C\x02\x02\x01\x01\
    \x11\x08\x01\x04\x01\x03?\x04C\x02\x02\x01\x01\x11\x08\x01\xc1\x07!\
    \x02\x15\t\x01\x15/\x01\x15\t\x01\x01\xc5\x07!\x02\x05\x04\x02\x01\
    \x03?\x04C\x02\x02\x01\x01\x11\x08\x01\x0c\x01\x05\x04\t\x01\x03?\
    \x04C\x02\x02\x01\x01\x11\x08\x01\x04C\x02\x02\x01\x0f\x01\x07\x08\
    \x01\xd5\x07!\x02\x15&\x01\x03@\n\x01\x15\x20\x01\x03@\x04\x05\x02\
    \x01\x03\x08\x01\x06J\x02\x01\x03\x11\x0c\x02\x01\x04\t\x01\x03\x01\
    \x15'\x01\x01\xe7\x07!\x02\x03B\x12\x01\x13A\x01\x05\x08(\x01\x03B\
    \x08\x01\x05\x06\t\x01\x05\x04\x08C\x02\x03\x01\x05\x01\x03\x01\x01\
    \x08\x01\x04C\x02\x02\x01\x0f\x01\r\x08\x01\xf7\x07!\x02\x17\x02\x01\
    \x01\xf7\x07!\x02\x03A\n\x01\x150\x01\x03A\x04\x05\x02\x01\x03\x08\
    \x01\x06J\x02\x01\x03\x11\x0c\x02\x01\x81\x08\t\x01\x03A\0\x94\x02\
    \x0e\x1c\x0e\x10\x1c\x0c\x10\x14\x08\x0c\x12\x08\x0c\x10\x10\x16\x0c\
    \n\x06\x08\x06\x06\x06\n\x16\x08\x16\x16\x1a\x16\x0c\x06\x08\x1a\n\
    \x06\n\x06\x08\x08\x08\x04\x18\x12\x08\x08\x0e\x08\n\x06\n\n\n\x06\
    \x04\x10\x16\x04\x0c\x08\x0c\x08\x08\x04\x0e\x0c\x08\x0c\x10\x0e\x08\
    \x08\x08\n\x08\x0e\x06\x10\x08\x04\x10\x16\x04\x12";static _STATIC_PARSER_TABLES: LazyLock<StaticParserTables> = LazyLock::new(|| {
    StaticParserTables::from_image(&_STATIC_PARSER_TABLE_WORDS)
        .expect("invalid static parser DFA table image; regenerate the parser")
});
static _STATIC_PARSER_TABLE_WORDS: [u32; 1211] = [
    1396983361, 4, 1211, 84, 12, 0, 0, 4294967295, 4294967295, 4294967295, 
    4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 0, 4294967295, 
    4294967295, 1, 4294967295, 2, 4294967295, 4294967295, 4294967295, 4294967295, 
    3, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 
    4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 
    4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4, 4294967295, 
    4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 
    5, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 
    4294967295, 4294967295, 4294967295, 4294967295, 6, 4294967295, 4294967295, 
    7, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 
    8, 4294967295, 4294967295, 9, 4294967295, 4294967295, 4294967295, 10, 
    4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 
    4294967295, 4294967295, 4294967295, 4294967295, 11, 0, 76, 76, 72, 148, 
    61, 209, 53, 262, 166, 428, 81, 509, 121, 630, 114, 744, 95, 839, 81, 
    920, 92, 1012, 84, 76, 8, 4, 2, 4294967295, 41, 100, 116, 4, 132, 140, 
    304, 0, 304, 0, 304, 0, 304, 0, 304, 0, 304, 0, 304, 0, 0, 0, 2, 1, 
    0, 2, 0, 0, 65536, 4294967295, 4294967295, 65537, 4294967295, 4294967295, 
    4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 
    4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 
    4294967295, 4294967295, 4294967295, 4294967295, 2147680255, 4294967295, 
    4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 
    4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 
    4294967295, 4294967295, 2147680255, 4294934530, 4294967295, 4294967295, 
    2147745791, 72, 11, 4, 2, 4294967295, 37, 100, 116, 4, 132, 140, 288, 
    0, 288, 0, 288, 0, 288, 0, 288, 0, 288, 0, 288, 0, 0, 2, 0, 1, 2, 0, 
    2, 0, 4294901760, 4294901761, 4294934529, 4294967295, 4294967295, 4294967295, 
    4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 
    4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 
    4294901762, 4294967295, 2147581953, 2147745791, 4294934531, 4294967295, 
    4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 
    4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 
    4294967295, 4294967295, 2147614719, 61, 13, 4, 2, 1, 30, 100, 116, 0, 
    116, 124, 244, 0, 244, 0, 244, 0, 244, 0, 244, 0, 244, 0, 244, 0, 0, 
    0, 1, 2, 65536, 4294967295, 65537, 4294967295, 4294967295, 4294967295, 
    4294967295, 4294967295, 4294967295, 4294967295, 2147647490, 4294967295, 
    4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 
    4294967295, 4294967295, 4294967295, 4294967295, 4294934531, 4294967295, 
    4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 
    4294967295, 2147680255, 53, 18, 4, 2, 1, 22, 100, 116, 0, 116, 124, 
    212, 0, 212, 0, 212, 0, 212, 0, 212, 0, 212, 0, 212, 0, 0, 2, 1, 0, 
    4294901760, 131071, 2147647489, 4294967295, 4294967295, 4294967295, 
    4294967295, 4294967295, 4294967295, 262143, 4294967295, 2147680255, 
    2147647490, 2147647489, 4294967295, 4294967295, 4294967295, 4294967295, 
    4294967295, 4294967295, 2147680255, 4294967295, 2147680255, 2147647490, 
    166, 36, 6, 1, 4294967295, 52, 100, 124, 6, 148, 160, 264, 4, 280, 92, 
    648, 4, 664, 0, 664, 0, 664, 0, 664, 0, 0, 2684354561, 1, 3221225473, 
    3221291009, 3221356545, 1, 0, 0, 0, 0, 0, 4294901760, 4294967295, 4294967295, 
    4294934529, 4294934530, 4294934530, 4294967295, 2147680255, 4294967295, 
    4294934530, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 
    4294967295, 4294967295, 4294967295, 4294967295, 2147745791, 2147778562, 
    2147680255, 4294967295, 4294967295, 4294967295, 2147876863, 4294967295, 
    4294934530, 2147680255, 377, 420, 382, 384, 161, 162, 163, 164, 165, 
    181, 183, 185, 192, 209, 211, 226, 228, 244, 246, 265, 271, 277, 278, 
    306, 308, 314, 319, 322, 324, 325, 329, 332, 334, 341, 345, 347, 354, 
    356, 358, 364, 366, 380, 382, 384, 390, 391, 397, 405, 406, 409, 410, 
    413, 424, 426, 437, 440, 444, 448, 450, 459, 467, 468, 472, 473, 477, 
    478, 482, 498, 501, 510, 511, 514, 515, 518, 534, 535, 536, 538, 541, 
    542, 543, 544, 548, 552, 554, 569, 573, 576, 597, 600, 608, 612, 628, 
    631, 640, 642, 0, 1, 2, 4, 81, 44, 4, 2, 4294967295, 46, 100, 116, 4, 
    132, 140, 324, 0, 324, 0, 324, 0, 324, 0, 324, 0, 324, 0, 324, 0, 0, 
    0, 2, 1, 0, 2, 0, 0, 65536, 4294967295, 4294967295, 65537, 4294967295, 
    4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 
    4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 131071, 
    4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 
    4294967295, 4294967295, 4294934530, 4294967295, 4294967295, 4294967295, 
    4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 
    4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 
    2147647490, 2147647491, 4294967295, 4294967295, 4294967295, 4294967295, 
    2147680255, 121, 55, 7, 3, 4294967295, 52, 100, 128, 7, 156, 172, 484, 
    0, 484, 0, 484, 0, 484, 0, 484, 0, 484, 0, 484, 0, 0, 0, 0, 2, 4, 3, 
    1, 0, 2, 2, 0, 0, 0, 0, 65536, 4294901762, 4294967295, 65535, 4294967295, 
    131073, 4294967295, 4294967295, 2147745791, 4294967295, 4294934532, 
    4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 
    4294967295, 4294967295, 4294967295, 4294967295, 4294934533, 4294967295, 
    4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294934531, 
    2147745791, 4294934531, 2147713027, 4294967295, 4294967295, 2147745791, 
    4294967295, 4294934531, 4294967295, 4294967295, 4294967295, 4294967295, 
    4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 2147745791, 
    2147713027, 4294967295, 4294934531, 2147713030, 2147909635, 2147713027, 
    4294967295, 4294934531, 2147713027, 4294934531, 2147713027, 4294967295, 
    4294967295, 2147745791, 2147745791, 4294934531, 4294967295, 4294967295, 
    4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 
    4294967295, 2147745791, 2147713027, 4294967295, 4294934531, 2147713030, 
    2147909635, 2147713027, 4294967295, 4294934531, 2147713027, 114, 58, 
    6, 3, 4294967295, 49, 100, 124, 6, 148, 160, 456, 0, 456, 0, 456, 0, 
    456, 0, 456, 0, 456, 0, 456, 0, 0, 0, 1, 0, 2684354561, 2, 0, 1, 0, 
    0, 0, 0, 65536, 196607, 4294967295, 4294967295, 65537, 4294967295, 4294967295, 
    4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 
    4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 
    4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 
    4294967295, 4294967295, 2147680255, 4294967295, 4294967295, 4294967295, 
    4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 
    4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 
    2147680255, 4294967295, 4294967295, 4294967295, 229378, 4294967295, 
    4294967295, 4294967295, 2147680255, 4294967295, 2147647490, 4294967295, 
    4294967295, 2147778564, 4294967295, 4294934533, 4294967295, 4294967295, 
    4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 
    4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 
    4294967295, 4294967295, 4294967295, 65535, 95, 65, 7, 2, 4294967295, 
    52, 100, 128, 7, 156, 172, 380, 0, 380, 0, 380, 0, 380, 0, 380, 0, 380, 
    0, 380, 0, 0, 2, 4, 0, 5, 3, 1, 0, 0, 0, 2, 0, 0, 0, 4294901760, 131071, 
    4294967295, 65535, 4294967295, 4294934529, 4294934530, 4294967295, 262143, 
    4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 
    4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 
    4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 
    4294967295, 4294934532, 2147876863, 4294934529, 4294934529, 4294934529, 
    4294967295, 2147614719, 4294967295, 4294934529, 4294967295, 4294967295, 
    4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 
    4294967295, 2147614719, 2147581953, 2147614719, 4294934529, 2147614719, 
    4294934529, 2147581953, 2147942399, 4294934529, 2147614719, 81, 68, 
    4, 2, 1, 50, 100, 116, 0, 116, 124, 324, 0, 324, 0, 324, 0, 324, 0, 
    324, 0, 324, 0, 324, 0, 0, 0, 1, 2, 65536, 4294967295, 4294967295, 4294967295, 
    4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 
    4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 
    4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 
    4294967295, 4294967295, 4294967295, 4294967295, 131071, 4294934530, 
    4294934530, 4294967295, 2147680255, 4294967295, 4294967295, 4294967295, 
    4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 
    4294967295, 4294967295, 4294967295, 4294934531, 4294967295, 4294967295, 
    4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 
    92, 72, 6, 2, 4294967295, 52, 100, 124, 6, 148, 160, 368, 0, 368, 0, 
    368, 0, 368, 0, 368, 0, 368, 0, 368, 0, 0, 1, 4, 0, 2, 3, 0, 0, 0, 2, 
    0, 0, 4294901760, 131071, 4294967295, 4294967295, 4294934529, 4294934530, 
    4294967295, 262143, 4294967295, 4294967295, 4294967295, 4294967295, 
    4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 
    4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 
    4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294934532, 
    2147778564, 4294934532, 4294967295, 2147811327, 4294967295, 4294934532, 
    4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 
    4294967295, 4294967295, 4294967295, 2147811327, 2147778564, 2147811327, 
    4294934532, 2147811327, 4294934532, 2147778564, 2147876863, 4294934532, 
    2147778564, 84, 83, 4, 2, 4294967295, 49, 100, 116, 4, 132, 140, 336, 
    0, 336, 0, 336, 0, 336, 0, 336, 0, 336, 0, 336, 0, 0, 0, 1, 2, 0, 1, 
    0, 0, 65536, 4294967295, 4294967295, 65537, 4294967295, 4294967295, 
    4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 
    4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 
    4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 
    4294967295, 4294967295, 2147680255, 4294967295, 4294967295, 4294967295, 
    4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 
    4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 
    2147680255, 4294967295, 4294967295, 4294967295, 2147713026, 4294967295, 
    4294967295, 4294967295, 2147680255
];