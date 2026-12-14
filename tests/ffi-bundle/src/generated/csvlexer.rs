// Generated from CSV.g4 by dbt-antlr 0.18
use dbt_antlr_runtime::prelude::*;
use dbt_antlr_runtime::atn::LexerATNSimulatorManager as ATNSimulatorManager;

dbt_antlr_runtime::check_version!("0","18");
pub const T__0:i32=1; 
pub const T__1:i32=2; 
pub const T__2:i32=3; 
pub const WS:i32=4; 
pub const TEXT:i32=5; 
pub const STRING:i32=6;

pub const channelNames: [&'static str;0+2] = [
    "DEFAULT_TOKEN_CHANNEL", "HIDDEN"
];

pub const modeNames: [&'static str;1] = [
    "DEFAULT_MODE"
];

pub const ruleNames: [&'static str;6] = [
    "T__0", "T__1", "T__2", "WS", "TEXT", "STRING"
];
pub const _LITERAL_NAMES: [Option<&'static str>;4] = [
	None, Some("','"), Some("'\\r'"), Some("'\\n'")
];
pub const _SYMBOLIC_NAMES: [Option<&'static str>;7]  = [
	None, None, None, None, Some("WS"), Some("TEXT"), Some("STRING")
];

static VOCABULARY: LazyLock<Box<dyn Vocabulary>> = LazyLock::new(|| Box::new(VocabularyImpl::new(_LITERAL_NAMES.iter(), _SYMBOLIC_NAMES.iter(), None)));

pub type LexerContext<'input, 'arena> = BaseRuleContext<'input, 'arena, EmptyNodeKind, EmptyCustomRuleContext<'input, 'arena>>;
pub type BaseLexerType<'input, 'arena, Input, TF> = BaseLexer<'input, 'arena, CSVLexerActions, Input, TF>;
pub fn lexer_simulator_manager() -> &'static ATNSimulatorManager { &ATN_SIMULATOR_MANAGER }

pub struct CSVLexer<'input, 'arena, Input, TF = CommonTokenFactory<'input, 'arena>>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: CharStream<'input>,
{
	base: BaseLexerType<'input, 'arena, Input, TF>,
}

dbt_antlr_runtime::impl_token_source! { CSVLexer }
dbt_antlr_runtime::impl_deref! { lexer => CSVLexer }

impl<'input, 'arena, Input, TF> CSVLexer<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: CharStream<'input>,
{
    pub fn new(arena: &'arena Arena, input: Input) -> Self {
        let actions = CSVLexerActions {
        };
        let base = BaseLexerType::new_base_lexer(input, actions, arena);
        Self { base }
    }
}

pub struct CSVLexerActions {
}

impl CSVLexerActions {
}

dbt_antlr_runtime::impl_lexer_recog! { CSVLexerActions, "CSVLexer.g4" }

static ATN_SIMULATOR_MANAGER: LazyLock<ATNSimulatorManager> = LazyLock::new(|| ATNSimulatorManager::new(&_ATN));
static _ATN: LazyLock<ATN> = LazyLock::new(|| {
    CompactATNDeserializer::new()
        .deserialize(_serializedATN)
        .expect("invalid compact lexer ATN")
});
const _serializedATN: &[u8] = b"\
    ATN\x01\0\x07*\x06\x03\x05\x01\x01\x01!\0\x05\x0b\0\x03\0\x13\0\x02\
    \0\n\0\x01#\0\x02\x02\x04\x03\x04\x04\x04\x05\x04\x06\x04\x07f\x01\
    \x06\x11\x01\x06\x01\n\x01\x0e\x01\x12\x01\x16\"\x02\x01\x18\x07\"\
    \x02\x01\x18\x07\"\x02\x01\x18\x07\"\x02\x01\x1a\x07\"\x02\x01$\x07\
    \"\x02\x01(\x07!\t\x15-\x01\x01\x17!\x02\x15\x0e\x01\x01\x17!\x02\
    \x15\x0b\x01\x01\x17!\x02\x07\x04\0\x04\x02\x01\x01\x08\x11K\x02\x01\
    \x03\x11\x0c\x01\x11\x01\x16\x04\x01\x01\x01!!\x02\x08\x04\x01\x04\
    \x02\x01\x01\x08\x11K\x02\x01\x03\x11\x0c\x01\x01'!\x02\x05\x0c#\x01\
    \x15#\x01\x05\x06#\x01\x08\x04\x02E\x02\x02\x01\x05\x01\x01\x08\x01\
    \x06J\x02\x01\x03\x11\x0c\x02\x01\x04\t\x01\x03\x01\x15#\x01\x019\0,\
    \x0e\x0c\x04\0\0\x02";