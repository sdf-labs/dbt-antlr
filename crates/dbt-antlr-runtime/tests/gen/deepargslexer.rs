// Generated from DeepArgs.g4 by dbt-antlr 0.17
use dbt_antlr_runtime::prelude::*;
use dbt_antlr_runtime::atn::LexerATNSimulatorManager as ATNSimulatorManager;

dbt_antlr_runtime::check_version!("0","17");
pub const T__0:i32=1; 
pub const T__1:i32=2; 
pub const T__2:i32=3; 
pub const ID:i32=4; 
pub const WS:i32=5;

pub const channelNames: [&'static str;0+2] = [
    "DEFAULT_TOKEN_CHANNEL", "HIDDEN"
];

pub const modeNames: [&'static str;1] = [
    "DEFAULT_MODE"
];

pub const ruleNames: [&'static str;5] = [
    "T__0", "T__1", "T__2", "ID", "WS"
];
pub const _LITERAL_NAMES: [Option<&'static str>;4] = [
	None, Some("'('"), Some("')'"), Some("'+'")
];
pub const _SYMBOLIC_NAMES: [Option<&'static str>;6]  = [
	None, None, None, None, Some("ID"), Some("WS")
];

static VOCABULARY: LazyLock<Box<dyn Vocabulary>> = LazyLock::new(|| Box::new(VocabularyImpl::new(_LITERAL_NAMES.iter(), _SYMBOLIC_NAMES.iter(), None)));

pub type LexerContext<'input, 'arena> = BaseRuleContext<'input, 'arena, EmptyNodeKind, EmptyCustomRuleContext<'input, 'arena>>;
pub type BaseLexerType<'input, 'arena, Input, TF> = BaseLexer<'input, 'arena, DeepArgsLexerActions, Input, TF>;
pub fn lexer_simulator_manager() -> &'static ATNSimulatorManager { &ATN_SIMULATOR_MANAGER }

pub struct DeepArgsLexer<'input, 'arena, Input, TF = CommonTokenFactory<'input, 'arena>>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: CharStream<'input>,
{
	base: BaseLexerType<'input, 'arena, Input, TF>,
}

dbt_antlr_runtime::impl_token_source! { DeepArgsLexer }
dbt_antlr_runtime::impl_deref! { lexer => DeepArgsLexer }

impl<'input, 'arena, Input, TF> DeepArgsLexer<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: CharStream<'input>,
{
    pub fn new(arena: &'arena Arena, input: Input) -> Self {
        let actions = DeepArgsLexerActions {
        };
        let base = BaseLexerType::new_base_lexer(input, actions, arena);
        Self { base }
    }
}

pub struct DeepArgsLexerActions {
}

impl DeepArgsLexerActions {
}

dbt_antlr_runtime::impl_lexer_recog! { DeepArgsLexerActions, "DeepArgsLexer.g4" }

static ATN_SIMULATOR_MANAGER: LazyLock<ATNSimulatorManager> = LazyLock::new(|| ATNSimulatorManager::new(&_ATN));
static _ATN: LazyLock<ATN> = LazyLock::new(|| {
    CompactATNDeserializer::new()
        .deserialize(_serializedATN)
        .expect("invalid compact lexer ATN")
});
static _serializedATN: &[u8] = b"\
    ATN\x01\0\n\x1d\x05\x02\x03\x01\x01\x01\xc2\x01\x19\x03\x12\x01\x03\
    \0\x13\0\x02\x02\x04\x04\x04\x06\x04\x08\x04\nf\x01\x05\x11\x01\x06\
    \x01\n\x01\x0e\x01\x12\"\x02\x01\x14\x07\"\x02\x01\x14\x07\"\x02\x01\
    \x14\x07\"\x02\x01\x16\x07\"\x02\x01\x1c\x07!\x07\x15P\x01\x01\x13!\
    \x02\x15R\x01\x01\x13!\x02\x15V\x01\x01\x13!\x02\x07\x04\0\x04\x02\
    \x01\x01\x08\x11K\x02\x01\x03\x11\x0c\x01\x01\x19!\x02\x07\x04\x01\
    \x04\x02\x01\x01\x08\x11K\x02\x01\x03\x11\x0c\x01\x11\x01\x16\x08\0\
    \x01\x01#\0(\n\0\x06";