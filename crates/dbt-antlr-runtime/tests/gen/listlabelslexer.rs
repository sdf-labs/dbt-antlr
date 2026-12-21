// Generated from ListLabels.g4 by dbt-antlr 0.20
use dbt_antlr_runtime::prelude::*;
use dbt_antlr_runtime::atn::LexerATNSimulatorManager as ATNSimulatorManager;

dbt_antlr_runtime::check_version!("0","20");
pub const T__0:i32=1; 
pub const T__1:i32=2; 
pub const T__2:i32=3; 
pub const T__3:i32=4; 
pub const T__4:i32=5; 
pub const T__5:i32=6; 
pub const T__6:i32=7; 
pub const T__7:i32=8; 
pub const T__8:i32=9; 
pub const T__9:i32=10; 
pub const ID:i32=11; 
pub const INT:i32=12; 
pub const WS:i32=13;

pub const channelNames: [&'static str;0+2] = [
    "DEFAULT_TOKEN_CHANNEL", "HIDDEN"
];

pub const modeNames: [&'static str;1] = [
    "DEFAULT_MODE"
];

pub const ruleNames: [&'static str;13] = [
    "T__0", "T__1", "T__2", "T__3", "T__4", "T__5", "T__6", "T__7", "T__8", 
    "T__9", "ID", "INT", "WS"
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

pub type LexerContext<'input, 'arena> = BaseRuleContext<'input, 'arena, EmptyNodeKind, EmptyCustomRuleContext<'input, 'arena>>;
pub type BaseLexerType<'input, 'arena, Input, TF> = BaseLexer<'input, 'arena, ListLabelsLexerActions, Input, TF>;
pub fn lexer_simulator_manager() -> &'static ATNSimulatorManager { &ATN_SIMULATOR_MANAGER }

pub struct ListLabelsLexer<'input, 'arena, Input, TF = CommonTokenFactory<'input, 'arena>>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: CharStream<'input>,
{
	base: BaseLexerType<'input, 'arena, Input, TF>,
}

dbt_antlr_runtime::impl_token_source! { ListLabelsLexer }
dbt_antlr_runtime::impl_deref! { lexer => ListLabelsLexer }

impl<'input, 'arena, Input, TF> ListLabelsLexer<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: CharStream<'input>,
{
    pub fn new(arena: &'arena Arena, input: Input) -> Self {
        let actions = ListLabelsLexerActions {
        };
        let base = BaseLexerType::new_base_lexer(input, actions, arena);
        Self { base }
    }
}

pub struct ListLabelsLexerActions {
}

impl ListLabelsLexerActions {
}

dbt_antlr_runtime::impl_lexer_recog! { ListLabelsLexerActions, "ListLabelsLexer.g4" }

static ATN_SIMULATOR_MANAGER: LazyLock<ATNSimulatorManager> = LazyLock::new(|| ATNSimulatorManager::new(&_ATN));
static _ATN: LazyLock<ATN> = LazyLock::new(|| {
    CompactATNDeserializer::new()
        .deserialize(_serializedATN)
        .expect("invalid compact lexer ATN")
});
const _serializedATN: &[u8] = b"\
    ATN\x01\0\x0e@\r\x03\x04\x01\x01\x01b\x19\x011\t\x03\n\x01\x03\0\x13\
    \0\x02\x02\x04\x03\x04\x04\x04\x05\x04\x06\x04\x07\x04\x08\x04\t\x04\
    \n\x04\x0b\x04\x0c\x04\r\x04\x0ef\x01\r\x11\x01\x06\x01\n\x01\x0e\
    \x01\x12\x01\x16\x01\x1a\x01\x1e\x01\"\x01&\x01*\x01.\x012\"\x02\x01\
    4\x07\"\x02\x014\x07\"\x02\x014\x07\"\x02\x014\x07\"\x02\x014\x07\"\
    \x02\x014\x07\"\x02\x014\x07\"\x02\x014\x07\"\x02\x014\x07\"\x02\x01\
    4\x07\"\x02\x016\x07\"\x02\x01<\x07\"\x02\x01B\x07!\x17\x15-\x01\x01\
    3!\x02\x15<\x01\x013!\x02\x15>\x01\x013!\x02\x15}\x01\x013!\x02\x15,\
    \x01\x013!\x02\x15.\x01\x013!\x02\x15A\x01\x013!\x02\x15+\x01\x013!\
    \x02\x15_\x01\x013!\x02\x15\\\x01\x013!\x02\x07\x04\0\x04\x02\x01\
    \x01\x08\x11K\x02\x01\x03\x11\x0c\x01\x019!\x02\x07\x04\x01\x04\x02\
    \x01\x01\x08\x11K\x02\x01\x03\x11\x0c\x01\x01?!\x02\x07\x04\x02\x04\
    \x02\x01\x01\x08\x11K\x02\x01\x03\x11\x0c\x01\x11\x01\x16\r\x01\x01\
    \x01I\0d\n\n\0\x06";