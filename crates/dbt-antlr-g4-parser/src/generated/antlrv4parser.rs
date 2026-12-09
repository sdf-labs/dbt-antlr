// Generated from ANTLRv4Parser.g4 by dbt-antlr 0.16
use dbt_antlr_runtime::prelude::*;
use dbt_antlr_runtime::atn::ParserATNSimulatorManager as ATNSimulatorManager;
use super::antlrv4parserlistener::*;
dbt_antlr_runtime::check_version!("0","16");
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
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, GrammarSpecContext<TF::Tok>, RULE_grammarSpec, |_parentctx| GrammarSpecContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena GrammarSpecContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		/*------- Outer Most Alt 1 -------*/
		{
		recog._grammarDecl(134)?;
		recog.err_handler.sync(&mut recog.base, 138)?;
		_la = recog.base.input.la(1);
		while (((_la) & !0x3f) == 0 && ((1u64 << _la) & 61440) != 0) || _la==ANTLRv4Parser_AT {
			{
			{
			recog._prequelConstruct(135)?;
			}
			}
			recog.err_handler.sync(&mut recog.base, 140)?;
			_la = recog.base.input.la(1);
		}
		recog._rules(141)?;
		recog.err_handler.sync(&mut recog.base, 145)?;
		_la = recog.base.input.la(1);
		while _la==ANTLRv4Parser_MODE {
			{
			{
			recog._modeSpec(142)?;
			}
			}
			recog.err_handler.sync(&mut recog.base, 147)?;
			_la = recog.base.input.la(1);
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
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, GrammarDeclContext<TF::Tok>, RULE_grammarDecl, |_parentctx| GrammarDeclContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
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
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, GrammarTypeContext<TF::Tok>, RULE_grammarType, |_parentctx| GrammarTypeContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena GrammarTypeContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		recog.err_handler.sync(&mut recog.base, 159)?;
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
			_ => Err(ANTLRError::no_alt(&mut recog.base, 159))?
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
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, PrequelConstructContext<TF::Tok>, RULE_prequelConstruct, |_parentctx| PrequelConstructContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena PrequelConstructContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		recog.err_handler.sync(&mut recog.base, 166)?;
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
			_ => Err(ANTLRError::no_alt(&mut recog.base, 166))?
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
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, OptionsSpecContext<TF::Tok>, RULE_optionsSpec, |_parentctx| OptionsSpecContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena OptionsSpecContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		/*------- Outer Most Alt 1 -------*/
		{
		recog.base.match_token(ANTLRv4Parser_OPTIONS, 168, &mut recog.err_handler)?;
		recog.err_handler.sync(&mut recog.base, 174)?;
		_la = recog.base.input.la(1);
		while _la==ANTLRv4Parser_TOKEN_REF || _la==ANTLRv4Parser_RULE_REF {
			{
			{
			recog._option(169)?;
			recog.base.match_token(ANTLRv4Parser_SEMI, 170, &mut recog.err_handler)?;
			}
			}
			recog.err_handler.sync(&mut recog.base, 176)?;
			_la = recog.base.input.la(1);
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
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, OptionContext<TF::Tok>, RULE_option, |_parentctx| OptionContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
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
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, OptionValueContext<TF::Tok>, RULE_optionValue, |_parentctx| OptionValueContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena OptionValueContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		recog.err_handler.sync(&mut recog.base, 194)?;
		match recog.base.input.la(1) {
		    ANTLRv4Parser_TOKEN_REF |ANTLRv4Parser_RULE_REF  => {
		        /*------- Outer Most Alt 1 -------*/
		        {
		        recog._identifier(183)?;
		        recog.err_handler.sync(&mut recog.base, 188)?;
		        _la = recog.base.input.la(1);
		        while _la==ANTLRv4Parser_DOT {
		        	{
		        	{
		        	recog.base.match_token(ANTLRv4Parser_DOT, 184, &mut recog.err_handler)?;
		        	recog._identifier(185)?;
		        	}
		        	}
		        	recog.err_handler.sync(&mut recog.base, 190)?;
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
			_ => Err(ANTLRError::no_alt(&mut recog.base, 194))?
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
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, DelegateGrammarsContext<TF::Tok>, RULE_delegateGrammars, |_parentctx| DelegateGrammarsContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena DelegateGrammarsContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		/*------- Outer Most Alt 1 -------*/
		{
		recog.base.match_token(ANTLRv4Parser_IMPORT, 196, &mut recog.err_handler)?;
		recog._delegateGrammar(197)?;
		recog.err_handler.sync(&mut recog.base, 202)?;
		_la = recog.base.input.la(1);
		while _la==ANTLRv4Parser_COMMA {
			{
			{
			recog.base.match_token(ANTLRv4Parser_COMMA, 198, &mut recog.err_handler)?;
			recog._delegateGrammar(199)?;
			}
			}
			recog.err_handler.sync(&mut recog.base, 204)?;
			_la = recog.base.input.la(1);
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
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, DelegateGrammarContext<TF::Tok>, RULE_delegateGrammar, |_parentctx| DelegateGrammarContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena DelegateGrammarContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		recog.err_handler.sync(&mut recog.base, 212)?;
		match { let _sdp = recog.base.dfa_predict(8, 212)?; _sdp } {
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
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, TokensSpecContext<TF::Tok>, RULE_tokensSpec, |_parentctx| TokensSpecContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena TokensSpecContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		/*------- Outer Most Alt 1 -------*/
		{
		recog.base.match_token(ANTLRv4Parser_TOKENS, 214, &mut recog.err_handler)?;
		recog.err_handler.sync(&mut recog.base, 216)?;
		_la = recog.base.input.la(1);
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
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, ChannelsSpecContext<TF::Tok>, RULE_channelsSpec, |_parentctx| ChannelsSpecContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena ChannelsSpecContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		/*------- Outer Most Alt 1 -------*/
		{
		recog.base.match_token(ANTLRv4Parser_CHANNELS, 220, &mut recog.err_handler)?;
		recog.err_handler.sync(&mut recog.base, 222)?;
		_la = recog.base.input.la(1);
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
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, IdListContext<TF::Tok>, RULE_idList, |_parentctx| IdListContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena IdListContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
        let mut _alt: i32;
		/*------- Outer Most Alt 1 -------*/
		{
		recog._identifier(226)?;
		recog.err_handler.sync(&mut recog.base, 231)?;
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
			recog.err_handler.sync(&mut recog.base, 233)?;
			_alt = { let _sdp = recog.base.dfa_predict(11, 233)?; _sdp };
		}
		recog.err_handler.sync(&mut recog.base, 235)?;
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
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, Action_Context<TF::Tok>, RULE_action_, |_parentctx| Action_ContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena Action_Context<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		/*------- Outer Most Alt 1 -------*/
		{
		recog.base.match_token(ANTLRv4Parser_AT, 237, &mut recog.err_handler)?;
		recog.err_handler.sync(&mut recog.base, 241)?;
		match { let _sdp = recog.base.dfa_predict(13, 241)?; _sdp } {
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
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, ActionScopeNameContext<TF::Tok>, RULE_actionScopeName, |_parentctx| ActionScopeNameContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena ActionScopeNameContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		recog.err_handler.sync(&mut recog.base, 249)?;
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
			_ => Err(ANTLRError::no_alt(&mut recog.base, 249))?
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
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, ActionBlockContext<TF::Tok>, RULE_actionBlock, |_parentctx| ActionBlockContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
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
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, ArgActionBlockContext<TF::Tok>, RULE_argActionBlock, |_parentctx| ArgActionBlockContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena ArgActionBlockContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
        let mut _alt: i32;
		/*------- Outer Most Alt 1 -------*/
		{
		recog.base.match_token(ANTLRv4Parser_BEGIN_ARGUMENT, 253, &mut recog.err_handler)?;
		recog.err_handler.sync(&mut recog.base, 257)?;
		_alt = recog.get_interpreter().adaptive_predict(15, 257, &mut recog.base)?;
		while { _alt!=1 && _alt!=INVALID_ALT } {
			if _alt==1+1 {
				{
				{
				recog.base.match_token(ANTLRv4Parser_ARGUMENT_CONTENT, 254, &mut recog.err_handler)?;
				}
				} 
			}
			recog.err_handler.sync(&mut recog.base, 259)?;
			_alt = recog.get_interpreter().adaptive_predict(15, 259, &mut recog.base)?;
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
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, ModeSpecContext<TF::Tok>, RULE_modeSpec, |_parentctx| ModeSpecContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena ModeSpecContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		/*------- Outer Most Alt 1 -------*/
		{
		recog.base.match_token(ANTLRv4Parser_MODE, 262, &mut recog.err_handler)?;
		recog._identifier(263)?;
		recog.base.match_token(ANTLRv4Parser_SEMI, 264, &mut recog.err_handler)?;
		recog.err_handler.sync(&mut recog.base, 268)?;
		_la = recog.base.input.la(1);
		while _la==ANTLRv4Parser_TOKEN_REF || _la==ANTLRv4Parser_FRAGMENT {
			{
			{
			recog._lexerRuleSpec(265)?;
			}
			}
			recog.err_handler.sync(&mut recog.base, 270)?;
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
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, RulesContext<TF::Tok>, RULE_rules, |_parentctx| RulesContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena RulesContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		/*------- Outer Most Alt 1 -------*/
		{
		recog.err_handler.sync(&mut recog.base, 274)?;
		_la = recog.base.input.la(1);
		while (((_la) & !0x3f) == 0 && ((1u64 << _la) & 7405574) != 0) {
			{
			{
			recog._ruleSpec(271)?;
			}
			}
			recog.err_handler.sync(&mut recog.base, 276)?;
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
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, RuleSpecContext<TF::Tok>, RULE_ruleSpec, |_parentctx| RuleSpecContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena RuleSpecContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		recog.err_handler.sync(&mut recog.base, 279)?;
		match { let _sdp = recog.base.dfa_predict(18, 279)?; _sdp } {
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
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, ParserRuleSpecContext<TF::Tok>, RULE_parserRuleSpec, |_parentctx| ParserRuleSpecContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena ParserRuleSpecContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		/*------- Outer Most Alt 1 -------*/
		{
		recog.err_handler.sync(&mut recog.base, 282)?;
		_la = recog.base.input.la(1);
		if (((_la) & !0x3f) == 0 && ((1u64 << _la) & 7405568) != 0) {
			{
			recog._ruleModifiers(281)?;
			}
		}

		recog.base.match_token(ANTLRv4Parser_RULE_REF, 284, &mut recog.err_handler)?;
		recog.err_handler.sync(&mut recog.base, 286)?;
		_la = recog.base.input.la(1);
		if _la==ANTLRv4Parser_BEGIN_ARGUMENT {
			{
			recog._argActionBlock(285)?;
			}
		}

		recog.err_handler.sync(&mut recog.base, 289)?;
		_la = recog.base.input.la(1);
		if _la==ANTLRv4Parser_RETURNS {
			{
			recog._ruleReturns(288)?;
			}
		}

		recog.err_handler.sync(&mut recog.base, 292)?;
		_la = recog.base.input.la(1);
		if _la==ANTLRv4Parser_THROWS {
			{
			recog._throwsSpec(291)?;
			}
		}

		recog.err_handler.sync(&mut recog.base, 295)?;
		_la = recog.base.input.la(1);
		if _la==ANTLRv4Parser_LOCALS {
			{
			recog._localsSpec(294)?;
			}
		}

		recog.err_handler.sync(&mut recog.base, 300)?;
		_la = recog.base.input.la(1);
		while _la==ANTLRv4Parser_OPTIONS || _la==ANTLRv4Parser_AT {
			{
			{
			recog._rulePrequel(297)?;
			}
			}
			recog.err_handler.sync(&mut recog.base, 302)?;
			_la = recog.base.input.la(1);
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
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, ExceptionGroupContext<TF::Tok>, RULE_exceptionGroup, |_parentctx| ExceptionGroupContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena ExceptionGroupContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		/*------- Outer Most Alt 1 -------*/
		{
		recog.err_handler.sync(&mut recog.base, 311)?;
		_la = recog.base.input.la(1);
		while _la==ANTLRv4Parser_CATCH {
			{
			{
			recog._exceptionHandler(308)?;
			}
			}
			recog.err_handler.sync(&mut recog.base, 313)?;
			_la = recog.base.input.la(1);
		}
		recog.err_handler.sync(&mut recog.base, 315)?;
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
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, ExceptionHandlerContext<TF::Tok>, RULE_exceptionHandler, |_parentctx| ExceptionHandlerContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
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
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, FinallyClauseContext<TF::Tok>, RULE_finallyClause, |_parentctx| FinallyClauseContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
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
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, RulePrequelContext<TF::Tok>, RULE_rulePrequel, |_parentctx| RulePrequelContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena RulePrequelContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		recog.err_handler.sync(&mut recog.base, 326)?;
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
			_ => Err(ANTLRError::no_alt(&mut recog.base, 326))?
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
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, RuleReturnsContext<TF::Tok>, RULE_ruleReturns, |_parentctx| RuleReturnsContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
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
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, ThrowsSpecContext<TF::Tok>, RULE_throwsSpec, |_parentctx| ThrowsSpecContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena ThrowsSpecContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		/*------- Outer Most Alt 1 -------*/
		{
		recog.base.match_token(ANTLRv4Parser_THROWS, 331, &mut recog.err_handler)?;
		recog._qualifiedIdentifier(332)?;
		recog.err_handler.sync(&mut recog.base, 337)?;
		_la = recog.base.input.la(1);
		while _la==ANTLRv4Parser_COMMA {
			{
			{
			recog.base.match_token(ANTLRv4Parser_COMMA, 333, &mut recog.err_handler)?;
			recog._qualifiedIdentifier(334)?;
			}
			}
			recog.err_handler.sync(&mut recog.base, 339)?;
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
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, LocalsSpecContext<TF::Tok>, RULE_localsSpec, |_parentctx| LocalsSpecContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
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
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, RuleActionContext<TF::Tok>, RULE_ruleAction, |_parentctx| RuleActionContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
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
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, RuleModifiersContext<TF::Tok>, RULE_ruleModifiers, |_parentctx| RuleModifiersContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena RuleModifiersContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		/*------- Outer Most Alt 1 -------*/
		{
		recog.err_handler.sync(&mut recog.base, 348)?;
		_la = recog.base.input.la(1);
		loop {
			{
			{
			recog._ruleModifier(347)?;
			}
			}
			recog.err_handler.sync(&mut recog.base, 350)?;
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
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, RuleModifierContext<TF::Tok>, RULE_ruleModifier, |_parentctx| RuleModifierContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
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
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, RuleBlockContext<TF::Tok>, RULE_ruleBlock, |_parentctx| RuleBlockContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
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
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, RuleAltListContext<TF::Tok>, RULE_ruleAltList, |_parentctx| RuleAltListContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena RuleAltListContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		/*------- Outer Most Alt 1 -------*/
		{
		recog._labeledAlt(356)?;
		recog.err_handler.sync(&mut recog.base, 361)?;
		_la = recog.base.input.la(1);
		while _la==ANTLRv4Parser_OR {
			{
			{
			recog.base.match_token(ANTLRv4Parser_OR, 357, &mut recog.err_handler)?;
			recog._labeledAlt(358)?;
			}
			}
			recog.err_handler.sync(&mut recog.base, 363)?;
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
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, LabeledAltContext<TF::Tok>, RULE_labeledAlt, |_parentctx| LabeledAltContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena LabeledAltContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		/*------- Outer Most Alt 1 -------*/
		{
		recog._alternative(364)?;
		recog.err_handler.sync(&mut recog.base, 367)?;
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
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, LexerRuleSpecContext<TF::Tok>, RULE_lexerRuleSpec, |_parentctx| LexerRuleSpecContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena LexerRuleSpecContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		/*------- Outer Most Alt 1 -------*/
		{
		recog.err_handler.sync(&mut recog.base, 370)?;
		_la = recog.base.input.la(1);
		if _la==ANTLRv4Parser_FRAGMENT {
			{
			recog.base.match_token(ANTLRv4Parser_FRAGMENT, 369, &mut recog.err_handler)?;
			}
		}

		recog.base.match_token(ANTLRv4Parser_TOKEN_REF, 372, &mut recog.err_handler)?;
		recog.err_handler.sync(&mut recog.base, 374)?;
		_la = recog.base.input.la(1);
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
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, LexerRuleBlockContext<TF::Tok>, RULE_lexerRuleBlock, |_parentctx| LexerRuleBlockContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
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
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, LexerAltListContext<TF::Tok>, RULE_lexerAltList, |_parentctx| LexerAltListContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena LexerAltListContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		/*------- Outer Most Alt 1 -------*/
		{
		recog._lexerAlt(382)?;
		recog.err_handler.sync(&mut recog.base, 387)?;
		_la = recog.base.input.la(1);
		while _la==ANTLRv4Parser_OR {
			{
			{
			recog.base.match_token(ANTLRv4Parser_OR, 383, &mut recog.err_handler)?;
			recog._lexerAlt(384)?;
			}
			}
			recog.err_handler.sync(&mut recog.base, 389)?;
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
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, LexerAltContext<TF::Tok>, RULE_lexerAlt, |_parentctx| LexerAltContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena LexerAltContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		recog.err_handler.sync(&mut recog.base, 395)?;
		match { let _sdp = recog.base.dfa_predict(36, 395)?; if _sdp == INVALID_ALT { recog.get_interpreter().adaptive_predict(36, 395, &mut recog.base)? } else { _sdp } } {
			1 =>{
				/*------- Outer Most Alt 1 -------*/
				{
				recog._lexerElements(390)?;
				recog.err_handler.sync(&mut recog.base, 392)?;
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
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, LexerElementsContext<TF::Tok>, RULE_lexerElements, |_parentctx| LexerElementsContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena LexerElementsContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		recog.err_handler.sync(&mut recog.base, 403)?;
		match recog.base.input.la(1) {
		    ANTLRv4Parser_TOKEN_REF |ANTLRv4Parser_LEXER_CHAR_SET |ANTLRv4Parser_STRING_LITERAL |
		    ANTLRv4Parser_ACTION |ANTLRv4Parser_LPAREN |ANTLRv4Parser_DOT |ANTLRv4Parser_NOT  => {
		        /*------- Outer Most Alt 1 -------*/
		        {
		        recog.err_handler.sync(&mut recog.base, 398)?;
		        _la = recog.base.input.la(1);
		        loop {
		        	{
		        	{
		        	recog._lexerElement(397)?;
		        	}
		        	}
		        	recog.err_handler.sync(&mut recog.base, 400)?;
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
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, LexerElementContext<TF::Tok>, RULE_lexerElement, |_parentctx| LexerElementContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena LexerElementContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		recog.err_handler.sync(&mut recog.base, 417)?;
		match recog.base.input.la(1) {
		    ANTLRv4Parser_TOKEN_REF |ANTLRv4Parser_LEXER_CHAR_SET |ANTLRv4Parser_STRING_LITERAL |
		    ANTLRv4Parser_DOT |ANTLRv4Parser_NOT  => {
		        /*------- Outer Most Alt 1 -------*/
		        {
		        recog._lexerAtom(405)?;
		        recog.err_handler.sync(&mut recog.base, 407)?;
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
		        recog.err_handler.sync(&mut recog.base, 411)?;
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
		        recog.err_handler.sync(&mut recog.base, 415)?;
		        _la = recog.base.input.la(1);
		        if _la==ANTLRv4Parser_QUESTION {
		        	{
		        	recog.base.match_token(ANTLRv4Parser_QUESTION, 414, &mut recog.err_handler)?;
		        	}
		        }

		        }}
			_ => Err(ANTLRError::no_alt(&mut recog.base, 417))?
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
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, LexerBlockContext<TF::Tok>, RULE_lexerBlock, |_parentctx| LexerBlockContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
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
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, LexerCommandsContext<TF::Tok>, RULE_lexerCommands, |_parentctx| LexerCommandsContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena LexerCommandsContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		/*------- Outer Most Alt 1 -------*/
		{
		recog.base.match_token(ANTLRv4Parser_RARROW, 423, &mut recog.err_handler)?;
		recog._lexerCommand(424)?;
		recog.err_handler.sync(&mut recog.base, 429)?;
		_la = recog.base.input.la(1);
		while _la==ANTLRv4Parser_COMMA {
			{
			{
			recog.base.match_token(ANTLRv4Parser_COMMA, 425, &mut recog.err_handler)?;
			recog._lexerCommand(426)?;
			}
			}
			recog.err_handler.sync(&mut recog.base, 431)?;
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
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, LexerCommandContext<TF::Tok>, RULE_lexerCommand, |_parentctx| LexerCommandContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena LexerCommandContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		recog.err_handler.sync(&mut recog.base, 438)?;
		match { let _sdp = recog.base.dfa_predict(44, 438)?; _sdp } {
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
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, LexerCommandNameContext<TF::Tok>, RULE_lexerCommandName, |_parentctx| LexerCommandNameContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena LexerCommandNameContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		recog.err_handler.sync(&mut recog.base, 442)?;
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
			_ => Err(ANTLRError::no_alt(&mut recog.base, 442))?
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
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, LexerCommandExprContext<TF::Tok>, RULE_lexerCommandExpr, |_parentctx| LexerCommandExprContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena LexerCommandExprContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		recog.err_handler.sync(&mut recog.base, 446)?;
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
			_ => Err(ANTLRError::no_alt(&mut recog.base, 446))?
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
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, AltListContext<TF::Tok>, RULE_altList, |_parentctx| AltListContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena AltListContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		/*------- Outer Most Alt 1 -------*/
		{
		recog._alternative(448)?;
		recog.err_handler.sync(&mut recog.base, 453)?;
		_la = recog.base.input.la(1);
		while _la==ANTLRv4Parser_OR {
			{
			{
			recog.base.match_token(ANTLRv4Parser_OR, 449, &mut recog.err_handler)?;
			recog._alternative(450)?;
			}
			}
			recog.err_handler.sync(&mut recog.base, 455)?;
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
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, AlternativeContext<TF::Tok>, RULE_alternative, |_parentctx| AlternativeContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena AlternativeContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		recog.err_handler.sync(&mut recog.base, 465)?;
		match recog.base.input.la(1) {
		    ANTLRv4Parser_TOKEN_REF |ANTLRv4Parser_RULE_REF |ANTLRv4Parser_STRING_LITERAL |
		    ANTLRv4Parser_ACTION |ANTLRv4Parser_LPAREN |ANTLRv4Parser_LT |ANTLRv4Parser_DOT |
		    ANTLRv4Parser_NOT  => {
		        /*------- Outer Most Alt 1 -------*/
		        {
		        recog.err_handler.sync(&mut recog.base, 457)?;
		        _la = recog.base.input.la(1);
		        if _la==ANTLRv4Parser_LT {
		        	{
		        	recog._elementOptions(456)?;
		        	}
		        }

		        recog.err_handler.sync(&mut recog.base, 460)?;
		        _la = recog.base.input.la(1);
		        loop {
		        	{
		        	{
		        	recog._element(459)?;
		        	}
		        	}
		        	recog.err_handler.sync(&mut recog.base, 462)?;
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
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, ElementContext<TF::Tok>, RULE_element, |_parentctx| ElementContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena ElementContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		recog.err_handler.sync(&mut recog.base, 485)?;
		match { let _sdp = recog.base.dfa_predict(55, 485)?; _sdp } {
			1 =>{
				/*------- Outer Most Alt 1 -------*/
				{
				recog._labeledElement(467)?;
				recog.err_handler.sync(&mut recog.base, 470)?;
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
				recog.err_handler.sync(&mut recog.base, 475)?;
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
				recog.err_handler.sync(&mut recog.base, 480)?;
				_la = recog.base.input.la(1);
				if _la==ANTLRv4Parser_QUESTION {
					{
					recog.base.match_token(ANTLRv4Parser_QUESTION, 479, &mut recog.err_handler)?;
					}
				}

				recog.err_handler.sync(&mut recog.base, 483)?;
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
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, PredicateOptionsContext<TF::Tok>, RULE_predicateOptions, |_parentctx| PredicateOptionsContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena PredicateOptionsContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		/*------- Outer Most Alt 1 -------*/
		{
		recog.base.match_token(ANTLRv4Parser_LT, 487, &mut recog.err_handler)?;
		recog._predicateOption(488)?;
		recog.err_handler.sync(&mut recog.base, 493)?;
		_la = recog.base.input.la(1);
		while _la==ANTLRv4Parser_COMMA {
			{
			{
			recog.base.match_token(ANTLRv4Parser_COMMA, 489, &mut recog.err_handler)?;
			recog._predicateOption(490)?;
			}
			}
			recog.err_handler.sync(&mut recog.base, 495)?;
			_la = recog.base.input.la(1);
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
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, PredicateOptionContext<TF::Tok>, RULE_predicateOption, |_parentctx| PredicateOptionContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena PredicateOptionContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		recog.err_handler.sync(&mut recog.base, 506)?;
		match { let _sdp = recog.base.dfa_predict(58, 506)?; if _sdp == INVALID_ALT { recog.get_interpreter().adaptive_predict(58, 506, &mut recog.base)? } else { _sdp } } {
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
				recog.err_handler.sync(&mut recog.base, 504)?;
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
					_ => Err(ANTLRError::no_alt(&mut recog.base, 504))?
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
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, LabeledElementContext<TF::Tok>, RULE_labeledElement, |_parentctx| LabeledElementContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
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
		recog.err_handler.sync(&mut recog.base, 512)?;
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
			_ => Err(ANTLRError::no_alt(&mut recog.base, 512))?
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
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, EbnfContext<TF::Tok>, RULE_ebnf, |_parentctx| EbnfContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena EbnfContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		/*------- Outer Most Alt 1 -------*/
		{
		recog._block(514)?;
		recog.err_handler.sync(&mut recog.base, 516)?;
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
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, BlockSuffixContext<TF::Tok>, RULE_blockSuffix, |_parentctx| BlockSuffixContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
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
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, EbnfSuffixContext<TF::Tok>, RULE_ebnfSuffix, |_parentctx| EbnfSuffixContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena EbnfSuffixContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		recog.err_handler.sync(&mut recog.base, 532)?;
		match recog.base.input.la(1) {
		    ANTLRv4Parser_QUESTION  => {
		        /*------- Outer Most Alt 1 -------*/
		        {
		        recog.base.match_token(ANTLRv4Parser_QUESTION, 520, &mut recog.err_handler)?;
		        recog.err_handler.sync(&mut recog.base, 522)?;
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
		        recog.err_handler.sync(&mut recog.base, 526)?;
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
		        recog.err_handler.sync(&mut recog.base, 530)?;
		        _la = recog.base.input.la(1);
		        if _la==ANTLRv4Parser_QUESTION {
		        	{
		        	recog.base.match_token(ANTLRv4Parser_QUESTION, 529, &mut recog.err_handler)?;
		        	}
		        }

		        }}
			_ => Err(ANTLRError::no_alt(&mut recog.base, 532))?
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
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, LexerAtomContext<TF::Tok>, RULE_lexerAtom, |_parentctx| LexerAtomContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena LexerAtomContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		recog.err_handler.sync(&mut recog.base, 539)?;
		match { let _sdp = recog.base.dfa_predict(65, 539)?; _sdp } {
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
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, AtomContext<TF::Tok>, RULE_atom, |_parentctx| AtomContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena AtomContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		recog.err_handler.sync(&mut recog.base, 545)?;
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
			_ => Err(ANTLRError::no_alt(&mut recog.base, 545))?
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
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, WildcardContext<TF::Tok>, RULE_wildcard, |_parentctx| WildcardContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena WildcardContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		/*------- Outer Most Alt 1 -------*/
		{
		recog.base.match_token(ANTLRv4Parser_DOT, 547, &mut recog.err_handler)?;
		recog.err_handler.sync(&mut recog.base, 549)?;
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
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, NotSetContext<TF::Tok>, RULE_notSet, |_parentctx| NotSetContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena NotSetContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		recog.err_handler.sync(&mut recog.base, 555)?;
		match { let _sdp = recog.base.dfa_predict(68, 555)?; _sdp } {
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
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, BlockSetContext<TF::Tok>, RULE_blockSet, |_parentctx| BlockSetContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena BlockSetContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		/*------- Outer Most Alt 1 -------*/
		{
		recog.base.match_token(ANTLRv4Parser_LPAREN, 557, &mut recog.err_handler)?;
		recog._setElement(558)?;
		recog.err_handler.sync(&mut recog.base, 563)?;
		_la = recog.base.input.la(1);
		while _la==ANTLRv4Parser_OR {
			{
			{
			recog.base.match_token(ANTLRv4Parser_OR, 559, &mut recog.err_handler)?;
			recog._setElement(560)?;
			}
			}
			recog.err_handler.sync(&mut recog.base, 565)?;
			_la = recog.base.input.la(1);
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
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, SetElementContext<TF::Tok>, RULE_setElement, |_parentctx| SetElementContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena SetElementContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		recog.err_handler.sync(&mut recog.base, 578)?;
		match { let _sdp = recog.base.dfa_predict(72, 578)?; _sdp } {
			1 =>{
				/*------- Outer Most Alt 1 -------*/
				{
				recog.base.match_token(ANTLRv4Parser_TOKEN_REF, 568, &mut recog.err_handler)?;
				recog.err_handler.sync(&mut recog.base, 570)?;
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
				recog.err_handler.sync(&mut recog.base, 574)?;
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
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, BlockContext<TF::Tok>, RULE_block, |_parentctx| BlockContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena BlockContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		/*------- Outer Most Alt 1 -------*/
		{
		recog.base.match_token(ANTLRv4Parser_LPAREN, 580, &mut recog.err_handler)?;
		recog.err_handler.sync(&mut recog.base, 591)?;
		_la = recog.base.input.la(1);
		if _la==ANTLRv4Parser_OPTIONS || _la==ANTLRv4Parser_COLON || _la==ANTLRv4Parser_AT {
			{
			recog.err_handler.sync(&mut recog.base, 582)?;
			_la = recog.base.input.la(1);
			if _la==ANTLRv4Parser_OPTIONS {
				{
				recog._optionsSpec(581)?;
				}
			}

			recog.err_handler.sync(&mut recog.base, 587)?;
			_la = recog.base.input.la(1);
			while _la==ANTLRv4Parser_AT {
				{
				{
				recog._ruleAction(584)?;
				}
				}
				recog.err_handler.sync(&mut recog.base, 589)?;
				_la = recog.base.input.la(1);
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
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, RulerefContext<TF::Tok>, RULE_ruleref, |_parentctx| RulerefContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena RulerefContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		/*------- Outer Most Alt 1 -------*/
		{
		recog.base.match_token(ANTLRv4Parser_RULE_REF, 596, &mut recog.err_handler)?;
		recog.err_handler.sync(&mut recog.base, 598)?;
		_la = recog.base.input.la(1);
		if _la==ANTLRv4Parser_BEGIN_ARGUMENT {
			{
			recog._argActionBlock(597)?;
			}
		}

		recog.err_handler.sync(&mut recog.base, 601)?;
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
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, CharacterRangeContext<TF::Tok>, RULE_characterRange, |_parentctx| CharacterRangeContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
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
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, TerminalDefContext<TF::Tok>, RULE_terminalDef, |_parentctx| TerminalDefContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena TerminalDefContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		recog.err_handler.sync(&mut recog.base, 615)?;
		match recog.base.input.la(1) {
		    ANTLRv4Parser_TOKEN_REF  => {
		        /*------- Outer Most Alt 1 -------*/
		        {
		        recog.base.match_token(ANTLRv4Parser_TOKEN_REF, 607, &mut recog.err_handler)?;
		        recog.err_handler.sync(&mut recog.base, 609)?;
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
		        recog.err_handler.sync(&mut recog.base, 613)?;
		        _la = recog.base.input.la(1);
		        if _la==ANTLRv4Parser_LT {
		        	{
		        	recog._elementOptions(612)?;
		        	}
		        }

		        }}
			_ => Err(ANTLRError::no_alt(&mut recog.base, 615))?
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
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, ElementOptionsContext<TF::Tok>, RULE_elementOptions, |_parentctx| ElementOptionsContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena ElementOptionsContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		/*------- Outer Most Alt 1 -------*/
		{
		recog.base.match_token(ANTLRv4Parser_LT, 617, &mut recog.err_handler)?;
		recog._elementOption(618)?;
		recog.err_handler.sync(&mut recog.base, 623)?;
		_la = recog.base.input.la(1);
		while _la==ANTLRv4Parser_COMMA {
			{
			{
			recog.base.match_token(ANTLRv4Parser_COMMA, 619, &mut recog.err_handler)?;
			recog._elementOption(620)?;
			}
			}
			recog.err_handler.sync(&mut recog.base, 625)?;
			_la = recog.base.input.la(1);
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
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, ElementOptionContext<TF::Tok>, RULE_elementOption, |_parentctx| ElementOptionContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena ElementOptionContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		recog.err_handler.sync(&mut recog.base, 636)?;
		match { let _sdp = recog.base.dfa_predict(83, 636)?; _sdp } {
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
				recog.err_handler.sync(&mut recog.base, 634)?;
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
					_ => Err(ANTLRError::no_alt(&mut recog.base, 634))?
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
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, IdentifierContext<TF::Tok>, RULE_identifier, |_parentctx| IdentifierContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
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
        dbt_antlr_runtime::parse_rule!(recog = self, _parentctx, QualifiedIdentifierContext<TF::Tok>, RULE_qualifiedIdentifier, |_parentctx| QualifiedIdentifierContextExt::create(recog.get_arena(), _parentctx, _invoking_state); {
        let _local_ctx_fn = |recog: &Self| -> &'arena QualifiedIdentifierContext<TF::Tok> {recog.ctx().unwrap().as_rule_context().unwrap()};
		let mut _la: i32 = -1;
		/*------- Outer Most Alt 1 -------*/
		{
		recog._identifier(640)?;
		recog.err_handler.sync(&mut recog.base, 645)?;
		_la = recog.base.input.la(1);
		while _la==ANTLRv4Parser_DOT {
			{
			{
			recog.base.match_token(ANTLRv4Parser_DOT, 641, &mut recog.err_handler)?;
			recog._identifier(642)?;
			}
			}
			recog.err_handler.sync(&mut recog.base, 647)?;
			_la = recog.base.input.la(1);
		}
		}
		})
	}
}

static ATN_SIMULATOR_MANAGER: LazyLock<ATNSimulatorManager> = LazyLock::new(|| ATNSimulatorManager::new_with_static_parser_tables(&_ATN, &_STATIC_PARSER_TABLES));
static _ATN: LazyLock<ATN> = LazyLock::new(|| {
    PackedATNDeserializer::new()
        .deserialize(&_serializedATN)
        .expect("invalid packed parser ATN")
});
static _serializedATN: [u32; 8258] = [
    1346458702, 3, 16909060, 29, 56, 649, 686, 3, 5, 85, 67, 29, 4543, 4572, 
    3430, 8002, 15, 8017, 10, 8039, 85, 8124, 67, 8191, 67, 8258, 6, 8027, 
    12, 2, 0, 8, 0, 1, 4294967295, 4294967295, 7, 0, 16, 1, 0, 4294967295, 
    4294967295, 2, 1, 8, 1, 1, 4294967295, 4294967295, 7, 1, 16, 2, 0, 4294967295, 
    4294967295, 2, 2, 8, 2, 1, 4294967295, 4294967295, 7, 2, 16, 3, 0, 4294967295, 
    4294967295, 2, 3, 8, 3, 1, 4294967295, 4294967295, 7, 3, 16, 4, 0, 4294967295, 
    4294967295, 2, 4, 8, 4, 1, 4294967295, 4294967295, 7, 4, 16, 5, 0, 4294967295, 
    4294967295, 2, 5, 8, 5, 1, 4294967295, 4294967295, 7, 5, 16, 6, 0, 4294967295, 
    4294967295, 2, 6, 8, 6, 1, 4294967295, 4294967295, 7, 6, 16, 7, 0, 4294967295, 
    4294967295, 2, 7, 8, 7, 1, 4294967295, 4294967295, 7, 7, 16, 8, 0, 4294967295, 
    4294967295, 2, 8, 8, 8, 1, 4294967295, 4294967295, 7, 8, 16, 9, 0, 4294967295, 
    4294967295, 2, 9, 8, 9, 1, 4294967295, 4294967295, 7, 9, 16, 10, 0, 
    4294967295, 4294967295, 2, 10, 8, 10, 1, 4294967295, 4294967295, 7, 
    10, 16, 11, 0, 4294967295, 4294967295, 2, 11, 8, 11, 1, 4294967295, 
    4294967295, 7, 11, 16, 12, 0, 4294967295, 4294967295, 2, 12, 8, 12, 
    1, 4294967295, 4294967295, 7, 12, 16, 13, 0, 4294967295, 4294967295, 
    2, 13, 8, 13, 1, 4294967295, 4294967295, 7, 13, 16, 14, 0, 4294967295, 
    4294967295, 2, 14, 8, 14, 1, 4294967295, 4294967295, 7, 14, 16, 15, 
    0, 4294967295, 4294967295, 2, 15, 8, 15, 1, 4294967295, 4294967295, 
    7, 15, 16, 16, 0, 4294967295, 4294967295, 2, 16, 8, 16, 1, 4294967295, 
    4294967295, 7, 16, 16, 17, 0, 4294967295, 4294967295, 2, 17, 8, 17, 
    1, 4294967295, 4294967295, 7, 17, 16, 18, 0, 4294967295, 4294967295, 
    2, 18, 8, 18, 1, 4294967295, 4294967295, 7, 18, 16, 19, 0, 4294967295, 
    4294967295, 2, 19, 8, 19, 1, 4294967295, 4294967295, 7, 19, 16, 20, 
    0, 4294967295, 4294967295, 2, 20, 8, 20, 1, 4294967295, 4294967295, 
    7, 20, 16, 21, 0, 4294967295, 4294967295, 2, 21, 8, 21, 1, 4294967295, 
    4294967295, 7, 21, 16, 22, 0, 4294967295, 4294967295, 2, 22, 8, 22, 
    1, 4294967295, 4294967295, 7, 22, 16, 23, 0, 4294967295, 4294967295, 
    2, 23, 8, 23, 1, 4294967295, 4294967295, 7, 23, 16, 24, 0, 4294967295, 
    4294967295, 2, 24, 8, 24, 1, 4294967295, 4294967295, 7, 24, 16, 25, 
    0, 4294967295, 4294967295, 2, 25, 8, 25, 1, 4294967295, 4294967295, 
    7, 25, 16, 26, 0, 4294967295, 4294967295, 2, 26, 8, 26, 1, 4294967295, 
    4294967295, 7, 26, 16, 27, 0, 4294967295, 4294967295, 2, 27, 8, 27, 
    1, 4294967295, 4294967295, 7, 27, 16, 28, 0, 4294967295, 4294967295, 
    2, 28, 8, 28, 1, 4294967295, 4294967295, 7, 28, 16, 29, 0, 4294967295, 
    4294967295, 2, 29, 8, 29, 1, 4294967295, 4294967295, 7, 29, 16, 30, 
    0, 4294967295, 4294967295, 2, 30, 8, 30, 1, 4294967295, 4294967295, 
    7, 30, 16, 31, 0, 4294967295, 4294967295, 2, 31, 8, 31, 1, 4294967295, 
    4294967295, 7, 31, 16, 32, 0, 4294967295, 4294967295, 2, 32, 8, 32, 
    1, 4294967295, 4294967295, 7, 32, 16, 33, 0, 4294967295, 4294967295, 
    2, 33, 8, 33, 1, 4294967295, 4294967295, 7, 33, 16, 34, 0, 4294967295, 
    4294967295, 2, 34, 8, 34, 1, 4294967295, 4294967295, 7, 34, 16, 35, 
    0, 4294967295, 4294967295, 2, 35, 8, 35, 1, 4294967295, 4294967295, 
    7, 35, 16, 36, 0, 4294967295, 4294967295, 2, 36, 8, 36, 1, 4294967295, 
    4294967295, 7, 36, 16, 37, 0, 4294967295, 4294967295, 2, 37, 8, 37, 
    1, 4294967295, 4294967295, 7, 37, 16, 38, 0, 4294967295, 4294967295, 
    2, 38, 8, 38, 1, 4294967295, 4294967295, 7, 38, 16, 39, 0, 4294967295, 
    4294967295, 2, 39, 8, 39, 1, 4294967295, 4294967295, 7, 39, 16, 40, 
    0, 4294967295, 4294967295, 2, 40, 8, 40, 1, 4294967295, 4294967295, 
    7, 40, 16, 41, 0, 4294967295, 4294967295, 2, 41, 8, 41, 1, 4294967295, 
    4294967295, 7, 41, 16, 42, 0, 4294967295, 4294967295, 2, 42, 8, 42, 
    1, 4294967295, 4294967295, 7, 42, 16, 43, 0, 4294967295, 4294967295, 
    2, 43, 8, 43, 1, 4294967295, 4294967295, 7, 43, 16, 44, 0, 4294967295, 
    4294967295, 2, 44, 8, 44, 1, 4294967295, 4294967295, 7, 44, 16, 45, 
    0, 4294967295, 4294967295, 2, 45, 8, 45, 1, 4294967295, 4294967295, 
    7, 45, 16, 46, 0, 4294967295, 4294967295, 2, 46, 8, 46, 1, 4294967295, 
    4294967295, 7, 46, 16, 47, 0, 4294967295, 4294967295, 2, 47, 8, 47, 
    1, 4294967295, 4294967295, 7, 47, 16, 48, 0, 4294967295, 4294967295, 
    2, 48, 8, 48, 1, 4294967295, 4294967295, 7, 48, 16, 49, 0, 4294967295, 
    4294967295, 2, 49, 8, 49, 1, 4294967295, 4294967295, 7, 49, 16, 50, 
    0, 4294967295, 4294967295, 2, 50, 8, 50, 1, 4294967295, 4294967295, 
    7, 50, 16, 51, 0, 4294967295, 4294967295, 2, 51, 8, 51, 1, 4294967295, 
    4294967295, 7, 51, 16, 52, 0, 4294967295, 4294967295, 2, 52, 8, 52, 
    1, 4294967295, 4294967295, 7, 52, 16, 53, 0, 4294967295, 4294967295, 
    2, 53, 8, 53, 1, 4294967295, 4294967295, 7, 53, 16, 54, 0, 4294967295, 
    4294967295, 2, 54, 8, 54, 1, 4294967295, 4294967295, 7, 54, 16, 55, 
    0, 4294967295, 4294967295, 2, 55, 8, 55, 1, 4294967295, 4294967295, 
    7, 55, 16, 56, 0, 4294967295, 4294967295, 2, 56, 8, 56, 1, 4294967295, 
    4294967295, 7, 56, 16, 57, 0, 4294967295, 4294967295, 2, 57, 8, 57, 
    1, 4294967295, 4294967295, 7, 57, 16, 58, 0, 4294967295, 4294967295, 
    2, 58, 8, 58, 1, 4294967295, 4294967295, 7, 58, 16, 59, 0, 4294967295, 
    4294967295, 2, 59, 8, 59, 1, 4294967295, 4294967295, 7, 59, 16, 60, 
    0, 4294967295, 4294967295, 2, 60, 8, 60, 1, 4294967295, 4294967295, 
    7, 60, 16, 61, 0, 4294967295, 4294967295, 2, 61, 8, 61, 1, 4294967295, 
    4294967295, 7, 61, 16, 62, 0, 4294967295, 4294967295, 2, 62, 8, 62, 
    1, 4294967295, 4294967295, 7, 62, 16, 63, 0, 4294967295, 4294967295, 
    2, 63, 8, 63, 1, 4294967295, 4294967295, 7, 63, 16, 64, 0, 4294967295, 
    4294967295, 2, 64, 8, 64, 1, 4294967295, 4294967295, 7, 64, 16, 65, 
    0, 4294967295, 4294967295, 2, 65, 8, 65, 1, 4294967295, 4294967295, 
    7, 65, 16, 66, 0, 4294967295, 4294967295, 2, 66, 8, 66, 1, 4294967295, 
    4294967295, 7, 66, 16, 67, 0, 4294967295, 4294967295, 1, 0, 8, 67, 1, 
    4294967295, 4294967295, 1, 0, 8, 68, 1, 4294967295, 4294967295, 5, 0, 
    8, 69, 1, 137, 4294967295, 8, 0, 8, 70, 1, 4294967295, 4294967295, 10, 
    0, 8, 71, 2, 4294967295, 4294967295, 12, 0, 8, 73, 1, 4294967295, 140, 
    9, 0, 8, 74, 1, 4294967295, 4294967295, 1, 0, 8, 75, 1, 4294967295, 
    4294967295, 1, 0, 8, 76, 1, 4294967295, 4294967295, 5, 0, 8, 77, 1, 
    144, 4294967295, 8, 0, 8, 78, 1, 4294967295, 4294967295, 10, 0, 8, 79, 
    2, 4294967295, 4294967295, 12, 0, 8, 81, 1, 4294967295, 147, 9, 0, 8, 
    82, 1, 4294967295, 4294967295, 1, 0, 32, 83, 1, 4294967295, 4294967295, 
    1, 0, 8, 84, 1, 4294967295, 4294967295, 1, 1, 8, 85, 1, 4294967295, 
    4294967295, 1, 1, 8, 86, 1, 4294967295, 4294967295, 1, 1, 32, 87, 1, 
    4294967295, 4294967295, 1, 1, 8, 88, 1, 4294967295, 4294967295, 1, 2, 
    32, 89, 1, 4294967295, 4294967295, 1, 2, 32, 90, 1, 4294967295, 4294967295, 
    1, 2, 32, 91, 1, 4294967295, 4294967295, 1, 2, 32, 92, 1, 4294967295, 
    4294967295, 1, 2, 32, 93, 1, 4294967295, 4294967295, 3, 2, 8, 94, 3, 
    160, 4294967295, 8, 2, 8, 97, 1, 4294967295, 4294967295, 1, 3, 8, 98, 
    1, 4294967295, 4294967295, 1, 3, 8, 99, 1, 4294967295, 4294967295, 1, 
    3, 8, 100, 1, 4294967295, 4294967295, 1, 3, 8, 101, 1, 4294967295, 4294967295, 
    1, 3, 8, 102, 1, 4294967295, 4294967295, 3, 3, 8, 103, 5, 167, 4294967295, 
    8, 3, 8, 108, 1, 4294967295, 4294967295, 1, 4, 32, 109, 1, 4294967295, 
    4294967295, 1, 4, 8, 110, 1, 4294967295, 4294967295, 1, 4, 32, 111, 
    1, 4294967295, 4294967295, 1, 4, 8, 112, 1, 4294967295, 4294967295, 
    5, 4, 8, 113, 1, 173, 4294967295, 8, 4, 8, 114, 1, 4294967295, 4294967295, 
    10, 4, 8, 115, 2, 4294967295, 4294967295, 12, 4, 8, 117, 1, 4294967295, 
    176, 9, 4, 8, 118, 1, 4294967295, 4294967295, 1, 4, 32, 119, 1, 4294967295, 
    4294967295, 1, 4, 8, 120, 1, 4294967295, 4294967295, 1, 5, 8, 121, 1, 
    4294967295, 4294967295, 1, 5, 32, 122, 1, 4294967295, 4294967295, 1, 
    5, 8, 123, 1, 4294967295, 4294967295, 1, 5, 8, 124, 1, 4294967295, 4294967295, 
    1, 6, 8, 125, 1, 4294967295, 4294967295, 1, 6, 32, 126, 1, 4294967295, 
    4294967295, 1, 6, 8, 127, 1, 4294967295, 4294967295, 5, 6, 8, 128, 1, 
    187, 4294967295, 8, 6, 8, 129, 1, 4294967295, 4294967295, 10, 6, 8, 
    130, 2, 4294967295, 4294967295, 12, 6, 8, 132, 1, 4294967295, 190, 9, 
    6, 8, 133, 1, 4294967295, 4294967295, 1, 6, 32, 134, 1, 4294967295, 
    4294967295, 1, 6, 8, 135, 1, 4294967295, 4294967295, 1, 6, 32, 136, 
    1, 4294967295, 4294967295, 3, 6, 8, 137, 4, 195, 4294967295, 8, 6, 8, 
    141, 1, 4294967295, 4294967295, 1, 7, 32, 142, 1, 4294967295, 4294967295, 
    1, 7, 8, 143, 1, 4294967295, 4294967295, 1, 7, 32, 144, 1, 4294967295, 
    4294967295, 1, 7, 8, 145, 1, 4294967295, 4294967295, 5, 7, 8, 146, 1, 
    201, 4294967295, 8, 7, 8, 147, 1, 4294967295, 4294967295, 10, 7, 8, 
    148, 2, 4294967295, 4294967295, 12, 7, 8, 150, 1, 4294967295, 204, 9, 
    7, 8, 151, 1, 4294967295, 4294967295, 1, 7, 32, 152, 1, 4294967295, 
    4294967295, 1, 7, 8, 153, 1, 4294967295, 4294967295, 1, 8, 8, 154, 1, 
    4294967295, 4294967295, 1, 8, 32, 155, 1, 4294967295, 4294967295, 1, 
    8, 8, 156, 1, 4294967295, 4294967295, 1, 8, 8, 157, 1, 4294967295, 4294967295, 
    1, 8, 8, 158, 1, 4294967295, 4294967295, 3, 8, 8, 159, 2, 213, 4294967295, 
    8, 8, 8, 161, 1, 4294967295, 4294967295, 1, 9, 32, 162, 1, 4294967295, 
    4294967295, 1, 9, 8, 163, 1, 4294967295, 4294967295, 3, 9, 8, 164, 2, 
    217, 4294967295, 8, 9, 8, 166, 1, 4294967295, 4294967295, 1, 9, 32, 
    167, 1, 4294967295, 4294967295, 1, 9, 8, 168, 1, 4294967295, 4294967295, 
    1, 10, 32, 169, 1, 4294967295, 4294967295, 1, 10, 8, 170, 1, 4294967295, 
    4294967295, 3, 10, 8, 171, 2, 223, 4294967295, 8, 10, 8, 173, 1, 4294967295, 
    4294967295, 1, 10, 32, 174, 1, 4294967295, 4294967295, 1, 10, 8, 175, 
    1, 4294967295, 4294967295, 1, 11, 8, 176, 1, 4294967295, 4294967295, 
    1, 11, 32, 177, 1, 4294967295, 4294967295, 1, 11, 8, 178, 1, 4294967295, 
    4294967295, 5, 11, 8, 179, 1, 230, 4294967295, 8, 11, 8, 180, 1, 4294967295, 
    4294967295, 10, 11, 8, 181, 2, 4294967295, 4294967295, 12, 11, 8, 183, 
    1, 4294967295, 233, 9, 11, 8, 184, 1, 4294967295, 4294967295, 1, 11, 
    32, 185, 1, 4294967295, 4294967295, 3, 11, 8, 186, 2, 236, 4294967295, 
    8, 11, 8, 188, 1, 4294967295, 4294967295, 1, 12, 32, 189, 1, 4294967295, 
    4294967295, 1, 12, 8, 190, 1, 4294967295, 4294967295, 1, 12, 32, 191, 
    1, 4294967295, 4294967295, 1, 12, 8, 192, 1, 4294967295, 4294967295, 
    3, 12, 8, 193, 2, 242, 4294967295, 8, 12, 8, 195, 1, 4294967295, 4294967295, 
    1, 12, 8, 196, 1, 4294967295, 4294967295, 1, 12, 8, 197, 1, 4294967295, 
    4294967295, 1, 12, 8, 198, 1, 4294967295, 4294967295, 1, 13, 8, 199, 
    1, 4294967295, 4294967295, 1, 13, 32, 200, 1, 4294967295, 4294967295, 
    1, 13, 32, 201, 1, 4294967295, 4294967295, 3, 13, 8, 202, 3, 250, 4294967295, 
    8, 13, 8, 205, 1, 4294967295, 4294967295, 1, 14, 32, 206, 1, 4294967295, 
    4294967295, 1, 14, 8, 207, 1, 4294967295, 4294967295, 1, 15, 32, 208, 
    1, 4294967295, 4294967295, 1, 15, 32, 209, 1, 4294967295, 4294967295, 
    5, 15, 8, 210, 1, 256, 4294967295, 8, 15, 8, 211, 1, 4294967295, 4294967295, 
    10, 15, 9, 212, 2, 4294967295, 4294967295, 12, 15, 8, 214, 1, 4294967295, 
    259, 9, 15, 8, 215, 1, 4294967295, 4294967295, 1, 15, 32, 216, 1, 4294967295, 
    4294967295, 1, 15, 8, 217, 1, 4294967295, 4294967295, 1, 16, 32, 218, 
    1, 4294967295, 4294967295, 1, 16, 8, 219, 1, 4294967295, 4294967295, 
    1, 16, 32, 220, 1, 4294967295, 4294967295, 1, 16, 8, 221, 1, 4294967295, 
    4294967295, 5, 16, 8, 222, 1, 267, 4294967295, 8, 16, 8, 223, 1, 4294967295, 
    4294967295, 10, 16, 8, 224, 2, 4294967295, 4294967295, 12, 16, 8, 226, 
    1, 4294967295, 270, 9, 16, 8, 227, 1, 4294967295, 4294967295, 1, 17, 
    8, 228, 1, 4294967295, 4294967295, 5, 17, 8, 229, 1, 273, 4294967295, 
    8, 17, 8, 230, 1, 4294967295, 4294967295, 10, 17, 8, 231, 2, 4294967295, 
    4294967295, 12, 17, 8, 233, 1, 4294967295, 276, 9, 17, 8, 234, 1, 4294967295, 
    4294967295, 1, 18, 8, 235, 1, 4294967295, 4294967295, 1, 18, 8, 236, 
    1, 4294967295, 4294967295, 3, 18, 8, 237, 2, 280, 4294967295, 8, 18, 
    8, 239, 1, 4294967295, 4294967295, 1, 19, 8, 240, 1, 4294967295, 4294967295, 
    3, 19, 8, 241, 2, 283, 4294967295, 8, 19, 8, 243, 1, 4294967295, 4294967295, 
    1, 19, 32, 244, 1, 4294967295, 4294967295, 1, 19, 8, 245, 1, 4294967295, 
    4294967295, 3, 19, 8, 246, 2, 287, 4294967295, 8, 19, 8, 248, 1, 4294967295, 
    4294967295, 1, 19, 8, 249, 1, 4294967295, 4294967295, 3, 19, 8, 250, 
    2, 290, 4294967295, 8, 19, 8, 252, 1, 4294967295, 4294967295, 1, 19, 
    8, 253, 1, 4294967295, 4294967295, 3, 19, 8, 254, 2, 293, 4294967295, 
    8, 19, 8, 256, 1, 4294967295, 4294967295, 1, 19, 8, 257, 1, 4294967295, 
    4294967295, 3, 19, 8, 258, 2, 296, 4294967295, 8, 19, 8, 260, 1, 4294967295, 
    4294967295, 1, 19, 8, 261, 1, 4294967295, 4294967295, 5, 19, 8, 262, 
    1, 299, 4294967295, 8, 19, 8, 263, 1, 4294967295, 4294967295, 10, 19, 
    8, 264, 2, 4294967295, 4294967295, 12, 19, 8, 266, 1, 4294967295, 302, 
    9, 19, 8, 267, 1, 4294967295, 4294967295, 1, 19, 32, 268, 1, 4294967295, 
    4294967295, 1, 19, 8, 269, 1, 4294967295, 4294967295, 1, 19, 32, 270, 
    1, 4294967295, 4294967295, 1, 19, 8, 271, 1, 4294967295, 4294967295, 
    1, 19, 8, 272, 1, 4294967295, 4294967295, 1, 20, 8, 273, 1, 4294967295, 
    4294967295, 5, 20, 8, 274, 1, 310, 4294967295, 8, 20, 8, 275, 1, 4294967295, 
    4294967295, 10, 20, 8, 276, 2, 4294967295, 4294967295, 12, 20, 8, 278, 
    1, 4294967295, 313, 9, 20, 8, 279, 1, 4294967295, 4294967295, 1, 20, 
    8, 280, 1, 4294967295, 4294967295, 3, 20, 8, 281, 2, 316, 4294967295, 
    8, 20, 8, 283, 1, 4294967295, 4294967295, 1, 21, 32, 284, 1, 4294967295, 
    4294967295, 1, 21, 8, 285, 1, 4294967295, 4294967295, 1, 21, 8, 286, 
    1, 4294967295, 4294967295, 1, 21, 8, 287, 1, 4294967295, 4294967295, 
    1, 22, 32, 288, 1, 4294967295, 4294967295, 1, 22, 8, 289, 1, 4294967295, 
    4294967295, 1, 22, 8, 290, 1, 4294967295, 4294967295, 1, 23, 8, 291, 
    1, 4294967295, 4294967295, 1, 23, 8, 292, 1, 4294967295, 4294967295, 
    3, 23, 8, 293, 2, 327, 4294967295, 8, 23, 8, 295, 1, 4294967295, 4294967295, 
    1, 24, 32, 296, 1, 4294967295, 4294967295, 1, 24, 8, 297, 1, 4294967295, 
    4294967295, 1, 24, 8, 298, 1, 4294967295, 4294967295, 1, 25, 32, 299, 
    1, 4294967295, 4294967295, 1, 25, 8, 300, 1, 4294967295, 4294967295, 
    1, 25, 32, 301, 1, 4294967295, 4294967295, 1, 25, 8, 302, 1, 4294967295, 
    4294967295, 5, 25, 8, 303, 1, 336, 4294967295, 8, 25, 8, 304, 1, 4294967295, 
    4294967295, 10, 25, 8, 305, 2, 4294967295, 4294967295, 12, 25, 8, 307, 
    1, 4294967295, 339, 9, 25, 8, 308, 1, 4294967295, 4294967295, 1, 26, 
    32, 309, 1, 4294967295, 4294967295, 1, 26, 8, 310, 1, 4294967295, 4294967295, 
    1, 26, 8, 311, 1, 4294967295, 4294967295, 1, 27, 32, 312, 1, 4294967295, 
    4294967295, 1, 27, 8, 313, 1, 4294967295, 4294967295, 1, 27, 8, 314, 
    1, 4294967295, 4294967295, 1, 27, 8, 315, 1, 4294967295, 4294967295, 
    1, 28, 8, 316, 1, 4294967295, 4294967295, 4, 28, 8, 317, 1, 349, 4294967295, 
    8, 28, 8, 318, 1, 4294967295, 4294967295, 11, 28, 8, 319, 2, 4294967295, 
    4294967295, 12, 28, 8, 321, 1, 4294967295, 350, 1, 29, 32, 322, 1, 4294967295, 
    4294967295, 1, 29, 8, 323, 1, 4294967295, 4294967295, 1, 30, 8, 324, 
    1, 4294967295, 4294967295, 1, 30, 8, 325, 1, 4294967295, 4294967295, 
    1, 31, 8, 326, 1, 4294967295, 4294967295, 1, 31, 32, 327, 1, 4294967295, 
    4294967295, 1, 31, 8, 328, 1, 4294967295, 4294967295, 5, 31, 8, 329, 
    1, 360, 4294967295, 8, 31, 8, 330, 1, 4294967295, 4294967295, 10, 31, 
    8, 331, 2, 4294967295, 4294967295, 12, 31, 8, 333, 1, 4294967295, 363, 
    9, 31, 8, 334, 1, 4294967295, 4294967295, 1, 32, 8, 335, 1, 4294967295, 
    4294967295, 1, 32, 32, 336, 1, 4294967295, 4294967295, 1, 32, 8, 337, 
    1, 4294967295, 4294967295, 3, 32, 8, 338, 2, 368, 4294967295, 8, 32, 
    8, 340, 1, 4294967295, 4294967295, 1, 33, 32, 341, 1, 4294967295, 4294967295, 
    3, 33, 8, 342, 2, 371, 4294967295, 8, 33, 8, 344, 1, 4294967295, 4294967295, 
    1, 33, 32, 345, 1, 4294967295, 4294967295, 1, 33, 8, 346, 1, 4294967295, 
    4294967295, 3, 33, 8, 347, 2, 375, 4294967295, 8, 33, 8, 349, 1, 4294967295, 
    4294967295, 1, 33, 32, 350, 1, 4294967295, 4294967295, 1, 33, 8, 351, 
    1, 4294967295, 4294967295, 1, 33, 32, 352, 1, 4294967295, 4294967295, 
    1, 33, 8, 353, 1, 4294967295, 4294967295, 1, 34, 8, 354, 1, 4294967295, 
    4294967295, 1, 34, 8, 355, 1, 4294967295, 4294967295, 1, 35, 8, 356, 
    1, 4294967295, 4294967295, 1, 35, 32, 357, 1, 4294967295, 4294967295, 
    1, 35, 8, 358, 1, 4294967295, 4294967295, 5, 35, 8, 359, 1, 386, 4294967295, 
    8, 35, 8, 360, 1, 4294967295, 4294967295, 10, 35, 8, 361, 2, 4294967295, 
    4294967295, 12, 35, 8, 363, 1, 4294967295, 389, 9, 35, 8, 364, 1, 4294967295, 
    4294967295, 1, 36, 8, 365, 1, 4294967295, 4294967295, 1, 36, 8, 366, 
    1, 4294967295, 4294967295, 3, 36, 8, 367, 2, 393, 4294967295, 8, 36, 
    8, 369, 1, 4294967295, 4294967295, 1, 36, 8, 370, 1, 4294967295, 4294967295, 
    3, 36, 8, 371, 2, 396, 4294967295, 8, 36, 8, 373, 1, 4294967295, 4294967295, 
    1, 37, 8, 374, 1, 4294967295, 4294967295, 4, 37, 8, 375, 1, 399, 4294967295, 
    8, 37, 8, 376, 1, 4294967295, 4294967295, 11, 37, 8, 377, 2, 4294967295, 
    4294967295, 12, 37, 8, 379, 1, 4294967295, 400, 1, 37, 8, 380, 1, 4294967295, 
    4294967295, 3, 37, 8, 381, 2, 404, 4294967295, 8, 37, 8, 383, 1, 4294967295, 
    4294967295, 1, 38, 8, 384, 1, 4294967295, 4294967295, 1, 38, 8, 385, 
    1, 4294967295, 4294967295, 3, 38, 8, 386, 2, 408, 4294967295, 8, 38, 
    8, 388, 1, 4294967295, 4294967295, 1, 38, 8, 389, 1, 4294967295, 4294967295, 
    1, 38, 8, 390, 1, 4294967295, 4294967295, 3, 38, 8, 391, 2, 412, 4294967295, 
    8, 38, 8, 393, 1, 4294967295, 4294967295, 1, 38, 8, 394, 1, 4294967295, 
    4294967295, 1, 38, 32, 395, 1, 4294967295, 4294967295, 3, 38, 8, 396, 
    2, 416, 4294967295, 8, 38, 8, 398, 1, 4294967295, 4294967295, 3, 38, 
    8, 399, 3, 418, 4294967295, 8, 38, 8, 402, 1, 4294967295, 4294967295, 
    1, 39, 32, 403, 1, 4294967295, 4294967295, 1, 39, 8, 404, 1, 4294967295, 
    4294967295, 1, 39, 32, 405, 1, 4294967295, 4294967295, 1, 39, 8, 406, 
    1, 4294967295, 4294967295, 1, 40, 32, 407, 1, 4294967295, 4294967295, 
    1, 40, 8, 408, 1, 4294967295, 4294967295, 1, 40, 32, 409, 1, 4294967295, 
    4294967295, 1, 40, 8, 410, 1, 4294967295, 4294967295, 5, 40, 8, 411, 
    1, 428, 4294967295, 8, 40, 8, 412, 1, 4294967295, 4294967295, 10, 40, 
    8, 413, 2, 4294967295, 4294967295, 12, 40, 8, 415, 1, 4294967295, 431, 
    9, 40, 8, 416, 1, 4294967295, 4294967295, 1, 41, 8, 417, 1, 4294967295, 
    4294967295, 1, 41, 32, 418, 1, 4294967295, 4294967295, 1, 41, 8, 419, 
    1, 4294967295, 4294967295, 1, 41, 32, 420, 1, 4294967295, 4294967295, 
    1, 41, 8, 421, 1, 4294967295, 4294967295, 1, 41, 8, 422, 1, 4294967295, 
    4294967295, 3, 41, 8, 423, 2, 439, 4294967295, 8, 41, 8, 425, 1, 4294967295, 
    4294967295, 1, 42, 8, 426, 1, 4294967295, 4294967295, 1, 42, 32, 427, 
    1, 4294967295, 4294967295, 3, 42, 8, 428, 2, 443, 4294967295, 8, 42, 
    8, 430, 1, 4294967295, 4294967295, 1, 43, 8, 431, 1, 4294967295, 4294967295, 
    1, 43, 32, 432, 1, 4294967295, 4294967295, 3, 43, 8, 433, 2, 447, 4294967295, 
    8, 43, 8, 435, 1, 4294967295, 4294967295, 1, 44, 8, 436, 1, 4294967295, 
    4294967295, 1, 44, 32, 437, 1, 4294967295, 4294967295, 1, 44, 8, 438, 
    1, 4294967295, 4294967295, 5, 44, 8, 439, 1, 452, 4294967295, 8, 44, 
    8, 440, 1, 4294967295, 4294967295, 10, 44, 8, 441, 2, 4294967295, 4294967295, 
    12, 44, 8, 443, 1, 4294967295, 455, 9, 44, 8, 444, 1, 4294967295, 4294967295, 
    1, 45, 8, 445, 1, 4294967295, 4294967295, 3, 45, 8, 446, 2, 458, 4294967295, 
    8, 45, 8, 448, 1, 4294967295, 4294967295, 1, 45, 8, 449, 1, 4294967295, 
    4294967295, 4, 45, 8, 450, 1, 461, 4294967295, 8, 45, 8, 451, 1, 4294967295, 
    4294967295, 11, 45, 8, 452, 2, 4294967295, 4294967295, 12, 45, 8, 454, 
    1, 4294967295, 462, 1, 45, 8, 455, 1, 4294967295, 4294967295, 3, 45, 
    8, 456, 2, 466, 4294967295, 8, 45, 8, 458, 1, 4294967295, 4294967295, 
    1, 46, 8, 459, 1, 4294967295, 4294967295, 1, 46, 8, 460, 1, 4294967295, 
    4294967295, 1, 46, 8, 461, 1, 4294967295, 4294967295, 3, 46, 8, 462, 
    2, 471, 4294967295, 8, 46, 8, 464, 1, 4294967295, 4294967295, 1, 46, 
    8, 465, 1, 4294967295, 4294967295, 1, 46, 8, 466, 1, 4294967295, 4294967295, 
    1, 46, 8, 467, 1, 4294967295, 4294967295, 3, 46, 8, 468, 2, 476, 4294967295, 
    8, 46, 8, 470, 1, 4294967295, 4294967295, 1, 46, 8, 471, 1, 4294967295, 
    4294967295, 1, 46, 8, 472, 1, 4294967295, 4294967295, 1, 46, 32, 473, 
    1, 4294967295, 4294967295, 3, 46, 8, 474, 2, 481, 4294967295, 8, 46, 
    8, 476, 1, 4294967295, 4294967295, 1, 46, 8, 477, 1, 4294967295, 4294967295, 
    3, 46, 8, 478, 2, 484, 4294967295, 8, 46, 8, 480, 1, 4294967295, 4294967295, 
    3, 46, 8, 481, 4, 486, 4294967295, 8, 46, 8, 485, 1, 4294967295, 4294967295, 
    1, 47, 32, 486, 1, 4294967295, 4294967295, 1, 47, 8, 487, 1, 4294967295, 
    4294967295, 1, 47, 32, 488, 1, 4294967295, 4294967295, 1, 47, 8, 489, 
    1, 4294967295, 4294967295, 5, 47, 8, 490, 1, 492, 4294967295, 8, 47, 
    8, 491, 1, 4294967295, 4294967295, 10, 47, 8, 492, 2, 4294967295, 4294967295, 
    12, 47, 8, 494, 1, 4294967295, 495, 9, 47, 8, 495, 1, 4294967295, 4294967295, 
    1, 47, 32, 496, 1, 4294967295, 4294967295, 1, 47, 8, 497, 1, 4294967295, 
    4294967295, 1, 48, 8, 498, 1, 4294967295, 4294967295, 1, 48, 8, 499, 
    1, 4294967295, 4294967295, 1, 48, 32, 500, 1, 4294967295, 4294967295, 
    1, 48, 8, 501, 1, 4294967295, 4294967295, 1, 48, 32, 502, 1, 4294967295, 
    4294967295, 1, 48, 32, 503, 1, 4294967295, 4294967295, 3, 48, 8, 504, 
    3, 505, 4294967295, 8, 48, 8, 507, 1, 4294967295, 4294967295, 3, 48, 
    8, 508, 2, 507, 4294967295, 8, 48, 8, 510, 1, 4294967295, 4294967295, 
    1, 49, 8, 511, 1, 4294967295, 4294967295, 1, 49, 32, 512, 1, 4294967295, 
    4294967295, 1, 49, 8, 513, 1, 4294967295, 4294967295, 1, 49, 8, 514, 
    1, 4294967295, 4294967295, 3, 49, 8, 515, 2, 513, 4294967295, 8, 49, 
    8, 517, 1, 4294967295, 4294967295, 1, 50, 8, 518, 1, 4294967295, 4294967295, 
    1, 50, 8, 519, 1, 4294967295, 4294967295, 3, 50, 8, 520, 2, 517, 4294967295, 
    8, 50, 8, 522, 1, 4294967295, 4294967295, 1, 51, 8, 523, 1, 4294967295, 
    4294967295, 1, 51, 8, 524, 1, 4294967295, 4294967295, 1, 52, 32, 525, 
    1, 4294967295, 4294967295, 1, 52, 32, 526, 1, 4294967295, 4294967295, 
    3, 52, 8, 527, 2, 523, 4294967295, 8, 52, 8, 529, 1, 4294967295, 4294967295, 
    1, 52, 32, 530, 1, 4294967295, 4294967295, 1, 52, 32, 531, 1, 4294967295, 
    4294967295, 3, 52, 8, 532, 2, 527, 4294967295, 8, 52, 8, 534, 1, 4294967295, 
    4294967295, 1, 52, 32, 535, 1, 4294967295, 4294967295, 1, 52, 32, 536, 
    1, 4294967295, 4294967295, 3, 52, 8, 537, 2, 531, 4294967295, 8, 52, 
    8, 539, 1, 4294967295, 4294967295, 3, 52, 8, 540, 3, 533, 4294967295, 
    8, 52, 8, 543, 1, 4294967295, 4294967295, 1, 53, 8, 544, 1, 4294967295, 
    4294967295, 1, 53, 8, 545, 1, 4294967295, 4294967295, 1, 53, 8, 546, 
    1, 4294967295, 4294967295, 1, 53, 32, 547, 1, 4294967295, 4294967295, 
    1, 53, 8, 548, 1, 4294967295, 4294967295, 3, 53, 8, 549, 5, 540, 4294967295, 
    8, 53, 8, 554, 1, 4294967295, 4294967295, 1, 54, 8, 555, 1, 4294967295, 
    4294967295, 1, 54, 8, 556, 1, 4294967295, 4294967295, 1, 54, 8, 557, 
    1, 4294967295, 4294967295, 1, 54, 8, 558, 1, 4294967295, 4294967295, 
    3, 54, 8, 559, 4, 546, 4294967295, 8, 54, 8, 563, 1, 4294967295, 4294967295, 
    1, 55, 32, 564, 1, 4294967295, 4294967295, 1, 55, 8, 565, 1, 4294967295, 
    4294967295, 3, 55, 8, 566, 2, 550, 4294967295, 8, 55, 8, 568, 1, 4294967295, 
    4294967295, 1, 56, 32, 569, 1, 4294967295, 4294967295, 1, 56, 8, 570, 
    1, 4294967295, 4294967295, 1, 56, 32, 571, 1, 4294967295, 4294967295, 
    1, 56, 8, 572, 1, 4294967295, 4294967295, 3, 56, 8, 573, 2, 556, 4294967295, 
    8, 56, 8, 575, 1, 4294967295, 4294967295, 1, 57, 32, 576, 1, 4294967295, 
    4294967295, 1, 57, 8, 577, 1, 4294967295, 4294967295, 1, 57, 32, 578, 
    1, 4294967295, 4294967295, 1, 57, 8, 579, 1, 4294967295, 4294967295, 
    5, 57, 8, 580, 1, 562, 4294967295, 8, 57, 8, 581, 1, 4294967295, 4294967295, 
    10, 57, 8, 582, 2, 4294967295, 4294967295, 12, 57, 8, 584, 1, 4294967295, 
    565, 9, 57, 8, 585, 1, 4294967295, 4294967295, 1, 57, 32, 586, 1, 4294967295, 
    4294967295, 1, 57, 8, 587, 1, 4294967295, 4294967295, 1, 58, 32, 588, 
    1, 4294967295, 4294967295, 1, 58, 8, 589, 1, 4294967295, 4294967295, 
    3, 58, 8, 590, 2, 571, 4294967295, 8, 58, 8, 592, 1, 4294967295, 4294967295, 
    1, 58, 32, 593, 1, 4294967295, 4294967295, 1, 58, 8, 594, 1, 4294967295, 
    4294967295, 3, 58, 8, 595, 2, 575, 4294967295, 8, 58, 8, 597, 1, 4294967295, 
    4294967295, 1, 58, 8, 598, 1, 4294967295, 4294967295, 1, 58, 32, 599, 
    1, 4294967295, 4294967295, 3, 58, 8, 600, 4, 579, 4294967295, 8, 58, 
    8, 604, 1, 4294967295, 4294967295, 1, 59, 32, 605, 1, 4294967295, 4294967295, 
    1, 59, 8, 606, 1, 4294967295, 4294967295, 3, 59, 8, 607, 2, 583, 4294967295, 
    8, 59, 8, 609, 1, 4294967295, 4294967295, 1, 59, 8, 610, 1, 4294967295, 
    4294967295, 5, 59, 8, 611, 1, 586, 4294967295, 8, 59, 8, 612, 1, 4294967295, 
    4294967295, 10, 59, 8, 613, 2, 4294967295, 4294967295, 12, 59, 8, 615, 
    1, 4294967295, 589, 9, 59, 8, 616, 1, 4294967295, 4294967295, 1, 59, 
    32, 617, 1, 4294967295, 4294967295, 3, 59, 8, 618, 2, 592, 4294967295, 
    8, 59, 8, 620, 1, 4294967295, 4294967295, 1, 59, 8, 621, 1, 4294967295, 
    4294967295, 1, 59, 32, 622, 1, 4294967295, 4294967295, 1, 59, 8, 623, 
    1, 4294967295, 4294967295, 1, 60, 32, 624, 1, 4294967295, 4294967295, 
    1, 60, 8, 625, 1, 4294967295, 4294967295, 3, 60, 8, 626, 2, 599, 4294967295, 
    8, 60, 8, 628, 1, 4294967295, 4294967295, 1, 60, 8, 629, 1, 4294967295, 
    4294967295, 3, 60, 8, 630, 2, 602, 4294967295, 8, 60, 8, 632, 1, 4294967295, 
    4294967295, 1, 61, 32, 633, 1, 4294967295, 4294967295, 1, 61, 32, 634, 
    1, 4294967295, 4294967295, 1, 61, 32, 635, 1, 4294967295, 4294967295, 
    1, 61, 8, 636, 1, 4294967295, 4294967295, 1, 62, 32, 637, 1, 4294967295, 
    4294967295, 1, 62, 8, 638, 1, 4294967295, 4294967295, 3, 62, 8, 639, 
    2, 610, 4294967295, 8, 62, 8, 641, 1, 4294967295, 4294967295, 1, 62, 
    32, 642, 1, 4294967295, 4294967295, 1, 62, 8, 643, 1, 4294967295, 4294967295, 
    3, 62, 8, 644, 2, 614, 4294967295, 8, 62, 8, 646, 1, 4294967295, 4294967295, 
    3, 62, 8, 647, 2, 616, 4294967295, 8, 62, 8, 649, 1, 4294967295, 4294967295, 
    1, 63, 32, 650, 1, 4294967295, 4294967295, 1, 63, 8, 651, 1, 4294967295, 
    4294967295, 1, 63, 32, 652, 1, 4294967295, 4294967295, 1, 63, 8, 653, 
    1, 4294967295, 4294967295, 5, 63, 8, 654, 1, 622, 4294967295, 8, 63, 
    8, 655, 1, 4294967295, 4294967295, 10, 63, 8, 656, 2, 4294967295, 4294967295, 
    12, 63, 8, 658, 1, 4294967295, 625, 9, 63, 8, 659, 1, 4294967295, 4294967295, 
    1, 63, 32, 660, 1, 4294967295, 4294967295, 1, 63, 8, 661, 1, 4294967295, 
    4294967295, 1, 64, 8, 662, 1, 4294967295, 4294967295, 1, 64, 8, 663, 
    1, 4294967295, 4294967295, 1, 64, 32, 664, 1, 4294967295, 4294967295, 
    1, 64, 8, 665, 1, 4294967295, 4294967295, 1, 64, 32, 666, 1, 4294967295, 
    4294967295, 1, 64, 32, 667, 1, 4294967295, 4294967295, 3, 64, 8, 668, 
    3, 635, 4294967295, 8, 64, 8, 671, 1, 4294967295, 4294967295, 3, 64, 
    8, 672, 2, 637, 4294967295, 8, 64, 8, 674, 1, 4294967295, 4294967295, 
    1, 65, 32, 675, 1, 4294967295, 4294967295, 1, 65, 8, 676, 1, 4294967295, 
    4294967295, 1, 66, 8, 677, 1, 4294967295, 4294967295, 1, 66, 32, 678, 
    1, 4294967295, 4294967295, 1, 66, 8, 679, 1, 4294967295, 4294967295, 
    5, 66, 8, 680, 1, 644, 4294967295, 8, 66, 8, 681, 1, 4294967295, 4294967295, 
    10, 66, 8, 682, 2, 4294967295, 4294967295, 12, 66, 8, 684, 1, 4294967295, 
    647, 9, 66, 8, 685, 1, 4294967295, 4294967295, 1, 66, 0, 686, 0, 4294967295, 
    4294967295, 1, 134, 0, 0, 0, 1, 150, 0, 0, 0, 1, 159, 0, 0, 0, 1, 166, 
    0, 0, 0, 1, 168, 0, 0, 0, 1, 179, 0, 0, 0, 1, 194, 0, 0, 0, 1, 196, 
    0, 0, 0, 1, 212, 0, 0, 0, 1, 214, 0, 0, 0, 1, 220, 0, 0, 0, 1, 226, 
    0, 0, 0, 1, 237, 0, 0, 0, 1, 249, 0, 0, 0, 1, 251, 0, 0, 0, 1, 253, 
    0, 0, 0, 1, 262, 0, 0, 0, 1, 274, 0, 0, 0, 1, 279, 0, 0, 0, 1, 282, 
    0, 0, 0, 1, 311, 0, 0, 0, 1, 317, 0, 0, 0, 1, 321, 0, 0, 0, 1, 326, 
    0, 0, 0, 1, 328, 0, 0, 0, 1, 331, 0, 0, 0, 1, 340, 0, 0, 0, 1, 343, 
    0, 0, 0, 1, 348, 0, 0, 0, 1, 352, 0, 0, 0, 1, 354, 0, 0, 0, 1, 356, 
    0, 0, 0, 1, 364, 0, 0, 0, 1, 370, 0, 0, 0, 1, 380, 0, 0, 0, 1, 382, 
    0, 0, 0, 1, 395, 0, 0, 0, 1, 403, 0, 0, 0, 1, 417, 0, 0, 0, 1, 419, 
    0, 0, 0, 1, 423, 0, 0, 0, 1, 438, 0, 0, 0, 1, 442, 0, 0, 0, 1, 446, 
    0, 0, 0, 1, 448, 0, 0, 0, 1, 465, 0, 0, 0, 1, 485, 0, 0, 0, 1, 487, 
    0, 0, 0, 1, 506, 0, 0, 0, 1, 508, 0, 0, 0, 1, 514, 0, 0, 0, 1, 518, 
    0, 0, 0, 1, 532, 0, 0, 0, 1, 539, 0, 0, 0, 1, 545, 0, 0, 0, 1, 547, 
    0, 0, 0, 1, 555, 0, 0, 0, 1, 557, 0, 0, 0, 1, 578, 0, 0, 0, 1, 580, 
    0, 0, 0, 1, 596, 0, 0, 0, 1, 603, 0, 0, 0, 1, 615, 0, 0, 0, 1, 617, 
    0, 0, 0, 1, 636, 0, 0, 0, 1, 638, 0, 0, 0, 1, 640, 0, 0, 0, 3, 2, 1, 
    138, 0, 3, 6, 3, 137, 0, 1, 135, 0, 0, 0, 1, 140, 0, 0, 0, 1, 136, 0, 
    0, 0, 1, 139, 0, 0, 0, 1, 141, 0, 0, 0, 1, 138, 0, 0, 0, 3, 34, 17, 
    145, 0, 3, 32, 16, 144, 0, 1, 142, 0, 0, 0, 1, 147, 0, 0, 0, 1, 143, 
    0, 0, 0, 1, 146, 0, 0, 0, 1, 148, 0, 0, 0, 1, 145, 0, 0, 0, 5, 149, 
    4294967295, 0, 0, 1, 1, 0, 0, 0, 3, 4, 2, 151, 0, 3, 130, 65, 152, 0, 
    5, 153, 32, 0, 0, 1, 3, 0, 0, 0, 5, 155, 17, 0, 0, 5, 160, 19, 0, 0, 
    5, 157, 18, 0, 0, 5, 160, 19, 0, 0, 5, 160, 19, 0, 0, 1, 154, 0, 0, 
    0, 1, 156, 0, 0, 0, 1, 158, 0, 0, 0, 1, 5, 0, 0, 0, 3, 8, 4, 167, 0, 
    3, 14, 7, 167, 0, 3, 18, 9, 167, 0, 3, 20, 10, 167, 0, 3, 24, 12, 167, 
    0, 1, 161, 0, 0, 0, 1, 162, 0, 0, 0, 1, 163, 0, 0, 0, 1, 164, 0, 0, 
    0, 1, 165, 0, 0, 0, 1, 7, 0, 0, 0, 5, 174, 12, 0, 0, 3, 10, 5, 170, 
    0, 5, 171, 32, 0, 0, 1, 173, 0, 0, 0, 1, 169, 0, 0, 0, 1, 176, 0, 0, 
    0, 1, 172, 0, 0, 0, 1, 175, 0, 0, 0, 1, 177, 0, 0, 0, 1, 174, 0, 0, 
    0, 5, 178, 35, 0, 0, 1, 9, 0, 0, 0, 3, 130, 65, 180, 0, 5, 181, 39, 
    0, 0, 3, 12, 6, 182, 0, 1, 11, 0, 0, 0, 3, 130, 65, 188, 0, 5, 185, 
    47, 0, 0, 3, 130, 65, 187, 0, 1, 184, 0, 0, 0, 1, 190, 0, 0, 0, 1, 186, 
    0, 0, 0, 1, 189, 0, 0, 0, 1, 195, 0, 0, 0, 1, 188, 0, 0, 0, 5, 195, 
    8, 0, 0, 3, 28, 14, 195, 0, 5, 195, 7, 0, 0, 1, 183, 0, 0, 0, 1, 191, 
    0, 0, 0, 1, 192, 0, 0, 0, 1, 193, 0, 0, 0, 1, 13, 0, 0, 0, 5, 197, 15, 
    0, 0, 3, 16, 8, 202, 0, 5, 199, 31, 0, 0, 3, 16, 8, 201, 0, 1, 198, 
    0, 0, 0, 1, 204, 0, 0, 0, 1, 200, 0, 0, 0, 1, 203, 0, 0, 0, 1, 205, 
    0, 0, 0, 1, 202, 0, 0, 0, 5, 206, 32, 0, 0, 1, 15, 0, 0, 0, 3, 130, 
    65, 208, 0, 5, 209, 39, 0, 0, 3, 130, 65, 210, 0, 1, 213, 0, 0, 0, 3, 
    130, 65, 213, 0, 1, 207, 0, 0, 0, 1, 211, 0, 0, 0, 1, 17, 0, 0, 0, 5, 
    216, 13, 0, 0, 3, 22, 11, 217, 0, 1, 215, 0, 0, 0, 1, 217, 0, 0, 0, 
    1, 218, 0, 0, 0, 5, 219, 35, 0, 0, 1, 19, 0, 0, 0, 5, 222, 14, 0, 0, 
    3, 22, 11, 223, 0, 1, 221, 0, 0, 0, 1, 223, 0, 0, 0, 1, 224, 0, 0, 0, 
    5, 225, 35, 0, 0, 1, 21, 0, 0, 0, 3, 130, 65, 231, 0, 5, 228, 31, 0, 
    0, 3, 130, 65, 230, 0, 1, 227, 0, 0, 0, 1, 233, 0, 0, 0, 1, 229, 0, 
    0, 0, 1, 232, 0, 0, 0, 1, 235, 0, 0, 0, 1, 231, 0, 0, 0, 5, 236, 31, 
    0, 0, 1, 234, 0, 0, 0, 1, 236, 0, 0, 0, 1, 23, 0, 0, 0, 5, 241, 48, 
    0, 0, 3, 26, 13, 239, 0, 5, 240, 30, 0, 0, 1, 242, 0, 0, 0, 1, 238, 
    0, 0, 0, 1, 242, 0, 0, 0, 1, 243, 0, 0, 0, 3, 130, 65, 244, 0, 3, 28, 
    14, 245, 0, 1, 25, 0, 0, 0, 3, 130, 65, 250, 0, 5, 250, 17, 0, 0, 5, 
    250, 18, 0, 0, 1, 246, 0, 0, 0, 1, 247, 0, 0, 0, 1, 248, 0, 0, 0, 1, 
    27, 0, 0, 0, 5, 252, 11, 0, 0, 1, 29, 0, 0, 0, 5, 257, 10, 0, 0, 5, 
    256, 55, 0, 0, 1, 254, 0, 0, 0, 1, 259, 0, 0, 0, 1, 258, 0, 0, 0, 1, 
    255, 0, 0, 0, 1, 260, 0, 0, 0, 1, 257, 0, 0, 0, 5, 261, 53, 0, 0, 1, 
    31, 0, 0, 0, 5, 263, 28, 0, 0, 3, 130, 65, 264, 0, 5, 268, 32, 0, 0, 
    3, 66, 33, 267, 0, 1, 265, 0, 0, 0, 1, 270, 0, 0, 0, 1, 266, 0, 0, 0, 
    1, 269, 0, 0, 0, 1, 33, 0, 0, 0, 1, 268, 0, 0, 0, 3, 36, 18, 273, 0, 
    1, 271, 0, 0, 0, 1, 276, 0, 0, 0, 1, 272, 0, 0, 0, 1, 275, 0, 0, 0, 
    1, 35, 0, 0, 0, 1, 274, 0, 0, 0, 3, 38, 19, 280, 0, 3, 66, 33, 280, 
    0, 1, 277, 0, 0, 0, 1, 278, 0, 0, 0, 1, 37, 0, 0, 0, 3, 56, 28, 283, 
    0, 1, 281, 0, 0, 0, 1, 283, 0, 0, 0, 1, 284, 0, 0, 0, 5, 286, 2, 0, 
    0, 3, 30, 15, 287, 0, 1, 285, 0, 0, 0, 1, 287, 0, 0, 0, 1, 289, 0, 0, 
    0, 3, 48, 24, 290, 0, 1, 288, 0, 0, 0, 1, 290, 0, 0, 0, 1, 292, 0, 0, 
    0, 3, 50, 25, 293, 0, 1, 291, 0, 0, 0, 1, 293, 0, 0, 0, 1, 295, 0, 0, 
    0, 3, 52, 26, 296, 0, 1, 294, 0, 0, 0, 1, 296, 0, 0, 0, 1, 300, 0, 0, 
    0, 3, 46, 23, 299, 0, 1, 297, 0, 0, 0, 1, 302, 0, 0, 0, 1, 298, 0, 0, 
    0, 1, 301, 0, 0, 0, 1, 303, 0, 0, 0, 1, 300, 0, 0, 0, 5, 304, 29, 0, 
    0, 3, 60, 30, 305, 0, 5, 306, 32, 0, 0, 3, 40, 20, 307, 0, 1, 39, 0, 
    0, 0, 3, 42, 21, 310, 0, 1, 308, 0, 0, 0, 1, 313, 0, 0, 0, 1, 309, 0, 
    0, 0, 1, 312, 0, 0, 0, 1, 315, 0, 0, 0, 1, 311, 0, 0, 0, 3, 44, 22, 
    316, 0, 1, 314, 0, 0, 0, 1, 316, 0, 0, 0, 1, 41, 0, 0, 0, 5, 318, 26, 
    0, 0, 3, 30, 15, 319, 0, 3, 28, 14, 320, 0, 1, 43, 0, 0, 0, 5, 322, 
    27, 0, 0, 3, 28, 14, 323, 0, 1, 45, 0, 0, 0, 3, 8, 4, 327, 0, 3, 54, 
    27, 327, 0, 1, 324, 0, 0, 0, 1, 325, 0, 0, 0, 1, 47, 0, 0, 0, 5, 329, 
    23, 0, 0, 3, 30, 15, 330, 0, 1, 49, 0, 0, 0, 5, 332, 25, 0, 0, 3, 132, 
    66, 337, 0, 5, 334, 31, 0, 0, 3, 132, 66, 336, 0, 1, 333, 0, 0, 0, 1, 
    339, 0, 0, 0, 1, 335, 0, 0, 0, 1, 338, 0, 0, 0, 1, 51, 0, 0, 0, 1, 337, 
    0, 0, 0, 5, 341, 24, 0, 0, 3, 30, 15, 342, 0, 1, 53, 0, 0, 0, 5, 344, 
    48, 0, 0, 3, 130, 65, 345, 0, 3, 28, 14, 346, 0, 1, 55, 0, 0, 0, 3, 
    58, 29, 349, 0, 1, 347, 0, 0, 0, 1, 350, 0, 0, 0, 1, 348, 0, 0, 0, 1, 
    351, 0, 0, 0, 1, 57, 0, 0, 0, 7, 353, 0, 0, 0, 1, 59, 0, 0, 0, 3, 62, 
    31, 355, 0, 1, 61, 0, 0, 0, 3, 64, 32, 361, 0, 5, 358, 44, 0, 0, 3, 
    64, 32, 360, 0, 1, 357, 0, 0, 0, 1, 363, 0, 0, 0, 1, 359, 0, 0, 0, 1, 
    362, 0, 0, 0, 1, 63, 0, 0, 0, 1, 361, 0, 0, 0, 3, 90, 45, 367, 0, 5, 
    366, 49, 0, 0, 3, 130, 65, 368, 0, 1, 365, 0, 0, 0, 1, 368, 0, 0, 0, 
    1, 65, 0, 0, 0, 5, 371, 16, 0, 0, 1, 369, 0, 0, 0, 1, 371, 0, 0, 0, 
    1, 372, 0, 0, 0, 5, 374, 1, 0, 0, 3, 8, 4, 375, 0, 1, 373, 0, 0, 0, 
    1, 375, 0, 0, 0, 1, 376, 0, 0, 0, 5, 377, 29, 0, 0, 3, 68, 34, 378, 
    0, 5, 379, 32, 0, 0, 1, 67, 0, 0, 0, 3, 70, 35, 381, 0, 1, 69, 0, 0, 
    0, 3, 72, 36, 387, 0, 5, 384, 44, 0, 0, 3, 72, 36, 386, 0, 1, 383, 0, 
    0, 0, 1, 389, 0, 0, 0, 1, 385, 0, 0, 0, 1, 388, 0, 0, 0, 1, 71, 0, 0, 
    0, 1, 387, 0, 0, 0, 3, 74, 37, 392, 0, 3, 80, 40, 393, 0, 1, 391, 0, 
    0, 0, 1, 393, 0, 0, 0, 1, 396, 0, 0, 0, 1, 396, 0, 0, 0, 1, 390, 0, 
    0, 0, 1, 394, 0, 0, 0, 1, 73, 0, 0, 0, 3, 76, 38, 399, 0, 1, 397, 0, 
    0, 0, 1, 400, 0, 0, 0, 1, 398, 0, 0, 0, 1, 401, 0, 0, 0, 1, 404, 0, 
    0, 0, 1, 404, 0, 0, 0, 1, 398, 0, 0, 0, 1, 402, 0, 0, 0, 1, 75, 0, 0, 
    0, 3, 106, 53, 407, 0, 3, 104, 52, 408, 0, 1, 406, 0, 0, 0, 1, 408, 
    0, 0, 0, 1, 418, 0, 0, 0, 3, 78, 39, 411, 0, 3, 104, 52, 412, 0, 1, 
    410, 0, 0, 0, 1, 412, 0, 0, 0, 1, 418, 0, 0, 0, 3, 28, 14, 415, 0, 5, 
    416, 40, 0, 0, 1, 414, 0, 0, 0, 1, 416, 0, 0, 0, 1, 418, 0, 0, 0, 1, 
    405, 0, 0, 0, 1, 409, 0, 0, 0, 1, 413, 0, 0, 0, 1, 77, 0, 0, 0, 5, 420, 
    33, 0, 0, 3, 70, 35, 421, 0, 5, 422, 34, 0, 0, 1, 79, 0, 0, 0, 5, 424, 
    36, 0, 0, 3, 82, 41, 429, 0, 5, 426, 31, 0, 0, 3, 82, 41, 428, 0, 1, 
    425, 0, 0, 0, 1, 431, 0, 0, 0, 1, 427, 0, 0, 0, 1, 430, 0, 0, 0, 1, 
    81, 0, 0, 0, 1, 429, 0, 0, 0, 3, 84, 42, 433, 0, 5, 434, 33, 0, 0, 3, 
    86, 43, 435, 0, 5, 436, 34, 0, 0, 1, 439, 0, 0, 0, 3, 84, 42, 439, 0, 
    1, 432, 0, 0, 0, 1, 437, 0, 0, 0, 1, 83, 0, 0, 0, 3, 130, 65, 443, 0, 
    5, 443, 28, 0, 0, 1, 440, 0, 0, 0, 1, 441, 0, 0, 0, 1, 85, 0, 0, 0, 
    3, 130, 65, 447, 0, 5, 447, 7, 0, 0, 1, 444, 0, 0, 0, 1, 445, 0, 0, 
    0, 1, 87, 0, 0, 0, 3, 90, 45, 453, 0, 5, 450, 44, 0, 0, 3, 90, 45, 452, 
    0, 1, 449, 0, 0, 0, 1, 455, 0, 0, 0, 1, 451, 0, 0, 0, 1, 454, 0, 0, 
    0, 1, 89, 0, 0, 0, 1, 453, 0, 0, 0, 3, 126, 63, 458, 0, 1, 456, 0, 0, 
    0, 1, 458, 0, 0, 0, 1, 460, 0, 0, 0, 3, 92, 46, 461, 0, 1, 459, 0, 0, 
    0, 1, 462, 0, 0, 0, 1, 460, 0, 0, 0, 1, 463, 0, 0, 0, 1, 466, 0, 0, 
    0, 1, 466, 0, 0, 0, 1, 457, 0, 0, 0, 1, 464, 0, 0, 0, 1, 91, 0, 0, 0, 
    3, 98, 49, 470, 0, 3, 104, 52, 471, 0, 1, 471, 0, 0, 0, 1, 468, 0, 0, 
    0, 1, 469, 0, 0, 0, 1, 486, 0, 0, 0, 3, 108, 54, 475, 0, 3, 104, 52, 
    476, 0, 1, 476, 0, 0, 0, 1, 473, 0, 0, 0, 1, 474, 0, 0, 0, 1, 486, 0, 
    0, 0, 3, 100, 50, 486, 0, 3, 28, 14, 480, 0, 5, 481, 40, 0, 0, 1, 479, 
    0, 0, 0, 1, 481, 0, 0, 0, 1, 483, 0, 0, 0, 3, 94, 47, 484, 0, 1, 482, 
    0, 0, 0, 1, 484, 0, 0, 0, 1, 486, 0, 0, 0, 1, 467, 0, 0, 0, 1, 472, 
    0, 0, 0, 1, 477, 0, 0, 0, 1, 478, 0, 0, 0, 1, 93, 0, 0, 0, 5, 488, 37, 
    0, 0, 3, 96, 48, 493, 0, 5, 490, 31, 0, 0, 3, 96, 48, 492, 0, 1, 489, 
    0, 0, 0, 1, 495, 0, 0, 0, 1, 491, 0, 0, 0, 1, 494, 0, 0, 0, 1, 496, 
    0, 0, 0, 1, 493, 0, 0, 0, 5, 497, 38, 0, 0, 1, 95, 0, 0, 0, 3, 128, 
    64, 507, 0, 3, 130, 65, 500, 0, 5, 504, 39, 0, 0, 3, 28, 14, 505, 0, 
    5, 505, 7, 0, 0, 5, 505, 8, 0, 0, 1, 501, 0, 0, 0, 1, 502, 0, 0, 0, 
    1, 503, 0, 0, 0, 1, 507, 0, 0, 0, 1, 498, 0, 0, 0, 1, 499, 0, 0, 0, 
    1, 97, 0, 0, 0, 3, 130, 65, 509, 0, 7, 512, 1, 0, 0, 3, 108, 54, 513, 
    0, 3, 118, 59, 513, 0, 1, 510, 0, 0, 0, 1, 511, 0, 0, 0, 1, 99, 0, 0, 
    0, 3, 118, 59, 516, 0, 3, 102, 51, 517, 0, 1, 515, 0, 0, 0, 1, 517, 
    0, 0, 0, 1, 101, 0, 0, 0, 3, 104, 52, 519, 0, 1, 103, 0, 0, 0, 5, 522, 
    40, 0, 0, 5, 523, 40, 0, 0, 1, 521, 0, 0, 0, 1, 523, 0, 0, 0, 1, 533, 
    0, 0, 0, 5, 526, 41, 0, 0, 5, 527, 40, 0, 0, 1, 525, 0, 0, 0, 1, 527, 
    0, 0, 0, 1, 533, 0, 0, 0, 5, 530, 43, 0, 0, 5, 531, 40, 0, 0, 1, 529, 
    0, 0, 0, 1, 531, 0, 0, 0, 1, 533, 0, 0, 0, 1, 520, 0, 0, 0, 1, 524, 
    0, 0, 0, 1, 528, 0, 0, 0, 1, 105, 0, 0, 0, 3, 122, 61, 540, 0, 3, 124, 
    62, 540, 0, 3, 112, 56, 540, 0, 5, 540, 3, 0, 0, 3, 110, 55, 540, 0, 
    1, 534, 0, 0, 0, 1, 535, 0, 0, 0, 1, 536, 0, 0, 0, 1, 537, 0, 0, 0, 
    1, 538, 0, 0, 0, 1, 107, 0, 0, 0, 3, 124, 62, 546, 0, 3, 120, 60, 546, 
    0, 3, 112, 56, 546, 0, 3, 110, 55, 546, 0, 1, 541, 0, 0, 0, 1, 542, 
    0, 0, 0, 1, 543, 0, 0, 0, 1, 544, 0, 0, 0, 1, 109, 0, 0, 0, 5, 549, 
    47, 0, 0, 3, 126, 63, 550, 0, 1, 548, 0, 0, 0, 1, 550, 0, 0, 0, 1, 111, 
    0, 0, 0, 5, 552, 50, 0, 0, 3, 116, 58, 556, 0, 5, 554, 50, 0, 0, 3, 
    114, 57, 556, 0, 1, 551, 0, 0, 0, 1, 553, 0, 0, 0, 1, 113, 0, 0, 0, 
    5, 558, 33, 0, 0, 3, 116, 58, 563, 0, 5, 560, 44, 0, 0, 3, 116, 58, 
    562, 0, 1, 559, 0, 0, 0, 1, 565, 0, 0, 0, 1, 561, 0, 0, 0, 1, 564, 0, 
    0, 0, 1, 566, 0, 0, 0, 1, 563, 0, 0, 0, 5, 567, 34, 0, 0, 1, 115, 0, 
    0, 0, 5, 570, 1, 0, 0, 3, 126, 63, 571, 0, 1, 569, 0, 0, 0, 1, 571, 
    0, 0, 0, 1, 579, 0, 0, 0, 5, 574, 8, 0, 0, 3, 126, 63, 575, 0, 1, 573, 
    0, 0, 0, 1, 575, 0, 0, 0, 1, 579, 0, 0, 0, 3, 122, 61, 579, 0, 5, 579, 
    3, 0, 0, 1, 568, 0, 0, 0, 1, 572, 0, 0, 0, 1, 576, 0, 0, 0, 1, 577, 
    0, 0, 0, 1, 117, 0, 0, 0, 5, 591, 33, 0, 0, 3, 8, 4, 583, 0, 1, 581, 
    0, 0, 0, 1, 583, 0, 0, 0, 1, 587, 0, 0, 0, 3, 54, 27, 586, 0, 1, 584, 
    0, 0, 0, 1, 589, 0, 0, 0, 1, 585, 0, 0, 0, 1, 588, 0, 0, 0, 1, 590, 
    0, 0, 0, 1, 587, 0, 0, 0, 5, 592, 29, 0, 0, 1, 582, 0, 0, 0, 1, 592, 
    0, 0, 0, 1, 593, 0, 0, 0, 3, 88, 44, 594, 0, 5, 595, 34, 0, 0, 1, 119, 
    0, 0, 0, 5, 598, 2, 0, 0, 3, 30, 15, 599, 0, 1, 597, 0, 0, 0, 1, 599, 
    0, 0, 0, 1, 601, 0, 0, 0, 3, 126, 63, 602, 0, 1, 600, 0, 0, 0, 1, 602, 
    0, 0, 0, 1, 121, 0, 0, 0, 5, 604, 8, 0, 0, 5, 605, 46, 0, 0, 5, 606, 
    8, 0, 0, 1, 123, 0, 0, 0, 5, 609, 1, 0, 0, 3, 126, 63, 610, 0, 1, 608, 
    0, 0, 0, 1, 610, 0, 0, 0, 1, 616, 0, 0, 0, 5, 613, 8, 0, 0, 3, 126, 
    63, 614, 0, 1, 612, 0, 0, 0, 1, 614, 0, 0, 0, 1, 616, 0, 0, 0, 1, 607, 
    0, 0, 0, 1, 611, 0, 0, 0, 1, 125, 0, 0, 0, 5, 618, 37, 0, 0, 3, 128, 
    64, 623, 0, 5, 620, 31, 0, 0, 3, 128, 64, 622, 0, 1, 619, 0, 0, 0, 1, 
    625, 0, 0, 0, 1, 621, 0, 0, 0, 1, 624, 0, 0, 0, 1, 626, 0, 0, 0, 1, 
    623, 0, 0, 0, 5, 627, 38, 0, 0, 1, 127, 0, 0, 0, 3, 132, 66, 637, 0, 
    3, 130, 65, 630, 0, 5, 634, 39, 0, 0, 3, 132, 66, 635, 0, 5, 635, 8, 
    0, 0, 5, 635, 7, 0, 0, 1, 631, 0, 0, 0, 1, 632, 0, 0, 0, 1, 633, 0, 
    0, 0, 1, 637, 0, 0, 0, 1, 628, 0, 0, 0, 1, 629, 0, 0, 0, 1, 129, 0, 
    0, 0, 7, 639, 2, 0, 0, 1, 131, 0, 0, 0, 3, 130, 65, 645, 0, 5, 642, 
    47, 0, 0, 3, 130, 65, 644, 0, 1, 641, 0, 0, 0, 1, 647, 0, 0, 0, 1, 643, 
    0, 0, 0, 1, 646, 0, 0, 0, 1, 133, 0, 0, 0, 1, 645, 0, 0, 0, 0, 2, 1, 
    0, 2, 2, 2, 1, 2, 2, 4, 1, 1, 4, 2, 16, 16, 20, 22, 39, 39, 42, 42, 
    1, 2, 7405568, 0, 0, 0, 0, 1152, 0, 0, 6, 0, 0, 0, 138, 145, 159, 166, 
    174, 188, 194, 202, 212, 216, 222, 231, 235, 241, 249, 257, 268, 274, 
    279, 282, 286, 289, 292, 295, 300, 311, 315, 326, 337, 350, 361, 367, 
    370, 374, 387, 392, 395, 400, 403, 407, 411, 415, 417, 429, 438, 442, 
    446, 453, 457, 462, 465, 470, 475, 480, 483, 485, 493, 504, 506, 512, 
    516, 522, 526, 530, 532, 539, 545, 549, 555, 563, 570, 574, 578, 582, 
    587, 591, 598, 601, 609, 613, 615, 623, 634, 636, 645, 0, 2, 4, 6, 8, 
    10, 12, 14, 16, 18, 20, 22, 24, 26, 28, 30, 32, 34, 36, 38, 40, 42, 
    44, 46, 48, 50, 52, 54, 56, 58, 60, 62, 64, 66, 68, 70, 72, 74, 76, 
    78, 80, 82, 84, 86, 88, 90, 92, 94, 96, 98, 100, 102, 104, 106, 108, 
    110, 112, 114, 116, 118, 120, 122, 124, 126, 128, 130, 132, 1, 3, 5, 
    7, 9, 11, 13, 15, 17, 19, 21, 23, 25, 27, 29, 31, 33, 35, 37, 39, 41, 
    43, 45, 47, 49, 51, 53, 55, 57, 59, 61, 63, 65, 67, 69, 71, 73, 75, 
    77, 79, 81, 83, 85, 87, 89, 91, 93, 95, 97, 99, 101, 103, 105, 107, 
    109, 111, 113, 115, 117, 119, 121, 123, 125, 127, 129, 131, 133
];static _STATIC_PARSER_TABLES: LazyLock<StaticParserTables> = LazyLock::new(|| {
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