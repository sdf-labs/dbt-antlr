// Generated from VisitorCalc.g4 by dbt-antlr 0.17
use dbt_antlr_runtime::prelude::*;
use dbt_antlr_runtime::atn::LexerATNSimulatorManager as ATNSimulatorManager;

dbt_antlr_runtime::check_version!("0","17");
pub const INT:i32=1; 
pub const MUL:i32=2; 
pub const DIV:i32=3; 
pub const ADD:i32=4; 
pub const SUB:i32=5; 
pub const WS:i32=6;

pub const channelNames: [&'static str;0+2] = [
    "DEFAULT_TOKEN_CHANNEL", "HIDDEN"
];

pub const modeNames: [&'static str;1] = [
    "DEFAULT_MODE"
];

pub const ruleNames: [&'static str;6] = [
    "INT", "MUL", "DIV", "ADD", "SUB", "WS"
];
pub const _LITERAL_NAMES: [Option<&'static str>;6] = [
	None, None, Some("'*'"), Some("'/'"), Some("'+'"), Some("'-'")
];
pub const _SYMBOLIC_NAMES: [Option<&'static str>;7]  = [
	None, Some("INT"), Some("MUL"), Some("DIV"), Some("ADD"), Some("SUB"), 
	Some("WS")
];

static VOCABULARY: LazyLock<Box<dyn Vocabulary>> = LazyLock::new(|| Box::new(VocabularyImpl::new(_LITERAL_NAMES.iter(), _SYMBOLIC_NAMES.iter(), None)));

pub type LexerContext<'input, 'arena> = BaseRuleContext<'input, 'arena, EmptyNodeKind, EmptyCustomRuleContext<'input, 'arena>>;
pub type BaseLexerType<'input, 'arena, Input, TF> = BaseLexer<'input, 'arena, VisitorCalcLexerActions, Input, TF>;
pub fn lexer_simulator_manager() -> &'static ATNSimulatorManager { &ATN_SIMULATOR_MANAGER }

pub struct VisitorCalcLexer<'input, 'arena, Input, TF = CommonTokenFactory<'input, 'arena>>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: CharStream<'input>,
{
	base: BaseLexerType<'input, 'arena, Input, TF>,
}

dbt_antlr_runtime::impl_token_source! { VisitorCalcLexer }
dbt_antlr_runtime::impl_deref! { lexer => VisitorCalcLexer }

impl<'input, 'arena, Input, TF> VisitorCalcLexer<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: CharStream<'input>,
{
    pub fn new(arena: &'arena Arena, input: Input) -> Self {
        let actions = VisitorCalcLexerActions {
        };
        let base = BaseLexerType::new_base_lexer(input, actions, arena);
        Self { base }
    }
}

pub struct VisitorCalcLexerActions {
}

impl VisitorCalcLexerActions {
}

dbt_antlr_runtime::impl_lexer_recog! { VisitorCalcLexerActions, "VisitorCalcLexer.g4" }

static ATN_SIMULATOR_MANAGER: LazyLock<ATNSimulatorManager> = LazyLock::new(|| ATNSimulatorManager::new(&_ATN));
static _ATN: LazyLock<ATN> = LazyLock::new(|| {
    CompactATNDeserializer::new()
        .deserialize(_serializedATN)
        .expect("invalid compact lexer ATN")
});
const _serializedATN: &[u8] = b"\
    ATN\x01\0\x07!\x06\x02\x03\x01\x01\x011\t\x02\n\0\x17\0\x02\x02\x04\
    \x03\x04\x04\x04\x05\x04\x06\x04\x07f\x01\x06\x11\x01\x06\x01\n\x01\
    \x0e\x01\x12\x01\x16\"\x02\x01\x1a\x07\"\x02\x01\x1e\x07\"\x02\x01\
    \x1e\x07\"\x02\x01\x1e\x07\"\x02\x01\x1e\x07\"\x02\x01\x20\x07!\t\
    \x07\x04\0\x04\x02\x01\x01\x08\x11K\x02\x01\x03\x11\x0c\x01\x01\x1d!\
    \x02\x15+\x01\x01\x1d!\x02\x150\x01\x01\x1d!\x02\x15,\x01\x01\x1d!\
    \x02\x15.\x01\x01\x1d!\x02\x07\x04\x01\x04\x02\x01\x01\x08\x11K\x02\
    \x01\x03\x11\x0c\x01\x11\x01\x16\x06\x01\x01\x01'\0\x20\x1a\0\0\x02";