// Generated from LabelKinds.g4 by dbt-antlr 0.17
use dbt_antlr_runtime::prelude::*;
use dbt_antlr_runtime::atn::LexerATNSimulatorManager as ATNSimulatorManager;

dbt_antlr_runtime::check_version!("0","17");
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
pub const T__10:i32=11; 
pub const T__11:i32=12; 
pub const T__12:i32=13; 
pub const T__13:i32=14; 
pub const T__14:i32=15; 
pub const ID:i32=16; 
pub const INT:i32=17; 
pub const WS:i32=18;

pub const channelNames: [&'static str;0+2] = [
    "DEFAULT_TOKEN_CHANNEL", "HIDDEN"
];

pub const modeNames: [&'static str;1] = [
    "DEFAULT_MODE"
];

pub const ruleNames: [&'static str;18] = [
    "T__0", "T__1", "T__2", "T__3", "T__4", "T__5", "T__6", "T__7", "T__8", 
    "T__9", "T__10", "T__11", "T__12", "T__13", "T__14", "ID", "INT", "WS"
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

pub type LexerContext<'input, 'arena> = BaseRuleContext<'input, 'arena, EmptyNodeKind, EmptyCustomRuleContext<'input, 'arena>>;
pub type BaseLexerType<'input, 'arena, Input, TF> = BaseLexer<'input, 'arena, LabelKindsLexerActions, Input, TF>;
pub fn lexer_simulator_manager() -> &'static ATNSimulatorManager { &ATN_SIMULATOR_MANAGER }

pub struct LabelKindsLexer<'input, 'arena, Input, TF = CommonTokenFactory<'input, 'arena>>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: CharStream<'input>,
{
	base: BaseLexerType<'input, 'arena, Input, TF>,
}

dbt_antlr_runtime::impl_token_source! { LabelKindsLexer }
dbt_antlr_runtime::impl_deref! { lexer => LabelKindsLexer }

impl<'input, 'arena, Input, TF> LabelKindsLexer<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: CharStream<'input>,
{
    pub fn new(arena: &'arena Arena, input: Input) -> Self {
        let actions = LabelKindsLexerActions {
        };
        let base = BaseLexerType::new_base_lexer(input, actions, arena);
        Self { base }
    }
}

pub struct LabelKindsLexerActions {
}

impl LabelKindsLexerActions {
}

dbt_antlr_runtime::impl_lexer_recog! { LabelKindsLexerActions, "LabelKindsLexer.g4" }

static ATN_SIMULATOR_MANAGER: LazyLock<ATNSimulatorManager> = LazyLock::new(|| ATNSimulatorManager::new(&_ATN));
static _ATN: LazyLock<ATN> = LazyLock::new(|| {
    CompactATNDeserializer::new()
        .deserialize(_serializedATN)
        .expect("invalid compact lexer ATN")
});
static _serializedATN: &[u8] = b"\
    ATN\x01\0$Y\x12\x03\x04\x01\x01\x01\xc2\x01\x19\x01`\t\x03\x12\x01\
    \x03\0\x13\0\x02\x02\x04\x04\x04\x06\x04\x08\x04\n\x04\x0c\x04\x0e\
    \x04\x10\x04\x12\x04\x14\x04\x16\x04\x18\x04\x1a\x04\x1c\x04\x1e\x04\
    \x20\x04\"\x04$f\x01\x12\x11\x01\x06\x01\n\x01\x0e\x01\x12\x01\x16\
    \x01\x1a\x01\x1e\x01\"\x01&\x01*\x01.\x012\x016\x01:\x01>\x01B\x01F\
    \"\x02\x01H\x07\"\x02\x01H\x07\"\x02\x01H\x07\"\x02\x01H\x07\"\x02\
    \x01H\x07\"\x02\x01H\x07\"\x02\x01H\x07\"\x02\x01H\x07\"\x02\x01N\
    \x07\"\x02\x01R\x07\"\x02\x01R\x07\"\x02\x01R\x07\"\x02\x01R\x07\"\
    \x02\x01R\x07\"\x02\x01R\x07\"\x02\x01T\x07\"\x02\x01Z\x07\"\x02\x01\
    `\x07!!\x15v\x01\x01G!\x02\x15z\x01\x01G!\x02\x15X\x01\x01G!\x02\x15\
    t\x01\x01G!\x02\x15V\x01\x01G!\x02\x15Z\x01\x01G!\x02\x15B\x01\x01G!\
    \x02\x15\xc6\x01\x01\x15\xc2\x01\x01\x15\xd8\x01\x01\x15\xd8\x01\x01\
    \x01M!\x02\x15\xde\x01\x01\x15\xe0\x01\x01\x15\xe8\x01\x01\x01Q!\x02\
    \x15~\x01\x01Q!\x02\x15J\x01\x01Q!\x02\x15T\x01\x01Q!\x02\x15P\x01\
    \x01Q!\x02\x15R\x01\x01Q!\x02\x15\x80\x01\x01\x01Q!\x02\x07\x04\0\
    \x04\x02\x01\x01\x08\x11K\x02\x01\x03\x11\x0c\x01\x01W!\x02\x07\x04\
    \x01\x04\x02\x01\x01\x08\x11K\x02\x01\x03\x11\x0c\x01\x01]!\x02\x07\
    \x04\x02\x04\x02\x01\x01\x08\x11K\x02\x01\x03\x11\x0c\x01\x11\x01\
    \x16\"\0\x01\x01g\0\x96\x01\n\n\0\x06";