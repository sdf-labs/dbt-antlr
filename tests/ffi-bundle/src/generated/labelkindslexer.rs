// Generated from LabelKinds.g4 by dbt-antlr 0.15
use dbt_antlr_runtime::prelude::*;
use dbt_antlr_runtime::atn::LexerATNSimulatorManager as ATNSimulatorManager;

dbt_antlr_runtime::check_version!("0","15");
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
pub const ID:i32=15; 
pub const INT:i32=16; 
pub const WS:i32=17;

pub const channelNames: [&'static str;0+2] = [
    "DEFAULT_TOKEN_CHANNEL", "HIDDEN"
];

pub const modeNames: [&'static str;1] = [
    "DEFAULT_MODE"
];

pub const ruleNames: [&'static str;17] = [
    "T__0", "T__1", "T__2", "T__3", "T__4", "T__5", "T__6", "T__7", "T__8", 
    "T__9", "T__10", "T__11", "T__12", "T__13", "ID", "INT", "WS"
];
pub const _LITERAL_NAMES: [Option<&'static str>;15] = [
	None, Some("';'"), Some("'='"), Some("','"), Some("':'"), Some("'+'"), 
	Some("'-'"), Some("'!'"), Some("'call'"), Some("'opt'"), Some("'?'"), Some("'*'"), 
	Some("'('"), Some("')'"), Some("'@'")
];
pub const _SYMBOLIC_NAMES: [Option<&'static str>;18]  = [
	None, None, None, None, None, None, None, None, None, None, None, None, 
	None, None, None, Some("ID"), Some("INT"), Some("WS")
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
static _ATN: LazyLock<ATN> =
    LazyLock::new(|| ATNDeserializer::new(None).deserialize(&mut _serializedATN.iter()));
static _serializedATN: [i32; 768] = [
    4, 0, 17, 85, 6, -1, 2, 0, 7, 0, 2, 1, 7, 1, 2, 2, 7, 2, 2, 3, 7, 3, 
    2, 4, 7, 4, 2, 5, 7, 5, 2, 6, 7, 6, 2, 7, 7, 7, 2, 8, 7, 8, 2, 9, 7, 
    9, 2, 10, 7, 10, 2, 11, 7, 11, 2, 12, 7, 12, 2, 13, 7, 13, 2, 14, 7, 
    14, 2, 15, 7, 15, 2, 16, 7, 16, 1, 0, 1, 0, 1, 1, 1, 1, 1, 2, 1, 2, 
    1, 3, 1, 3, 1, 4, 1, 4, 1, 5, 1, 5, 1, 6, 1, 6, 1, 7, 1, 7, 1, 7, 1, 
    7, 1, 7, 1, 8, 1, 8, 1, 8, 1, 8, 1, 9, 1, 9, 1, 10, 1, 10, 1, 11, 1, 
    11, 1, 12, 1, 12, 1, 13, 1, 13, 1, 14, 4, 14, 70, 8, 14, 11, 14, 12, 
    14, 71, 1, 15, 4, 15, 75, 8, 15, 11, 15, 12, 15, 76, 1, 16, 4, 16, 80, 
    8, 16, 11, 16, 12, 16, 81, 1, 16, 1, 16, 0, 0, 17, 1, 1, 3, 2, 5, 3, 
    7, 4, 9, 5, 11, 6, 13, 7, 15, 8, 17, 9, 19, 10, 21, 11, 23, 12, 25, 
    13, 27, 14, 29, 15, 31, 16, 33, 17, 1, 0, 3, 1, 0, 97, 122, 1, 0, 48, 
    57, 3, 0, 9, 10, 13, 13, 32, 32, 87, 0, 1, 1, 0, 0, 0, 0, 3, 1, 0, 0, 
    0, 0, 5, 1, 0, 0, 0, 0, 7, 1, 0, 0, 0, 0, 9, 1, 0, 0, 0, 0, 11, 1, 0, 
    0, 0, 0, 13, 1, 0, 0, 0, 0, 15, 1, 0, 0, 0, 0, 17, 1, 0, 0, 0, 0, 19, 
    1, 0, 0, 0, 0, 21, 1, 0, 0, 0, 0, 23, 1, 0, 0, 0, 0, 25, 1, 0, 0, 0, 
    0, 27, 1, 0, 0, 0, 0, 29, 1, 0, 0, 0, 0, 31, 1, 0, 0, 0, 0, 33, 1, 0, 
    0, 0, 1, 35, 1, 0, 0, 0, 3, 37, 1, 0, 0, 0, 5, 39, 1, 0, 0, 0, 7, 41, 
    1, 0, 0, 0, 9, 43, 1, 0, 0, 0, 11, 45, 1, 0, 0, 0, 13, 47, 1, 0, 0, 
    0, 15, 49, 1, 0, 0, 0, 17, 54, 1, 0, 0, 0, 19, 58, 1, 0, 0, 0, 21, 60, 
    1, 0, 0, 0, 23, 62, 1, 0, 0, 0, 25, 64, 1, 0, 0, 0, 27, 66, 1, 0, 0, 
    0, 29, 69, 1, 0, 0, 0, 31, 74, 1, 0, 0, 0, 33, 79, 1, 0, 0, 0, 35, 36, 
    5, 59, 0, 0, 36, 2, 1, 0, 0, 0, 37, 38, 5, 61, 0, 0, 38, 4, 1, 0, 0, 
    0, 39, 40, 5, 44, 0, 0, 40, 6, 1, 0, 0, 0, 41, 42, 5, 58, 0, 0, 42, 
    8, 1, 0, 0, 0, 43, 44, 5, 43, 0, 0, 44, 10, 1, 0, 0, 0, 45, 46, 5, 45, 
    0, 0, 46, 12, 1, 0, 0, 0, 47, 48, 5, 33, 0, 0, 48, 14, 1, 0, 0, 0, 49, 
    50, 5, 99, 0, 0, 50, 51, 5, 97, 0, 0, 51, 52, 5, 108, 0, 0, 52, 53, 
    5, 108, 0, 0, 53, 16, 1, 0, 0, 0, 54, 55, 5, 111, 0, 0, 55, 56, 5, 112, 
    0, 0, 56, 57, 5, 116, 0, 0, 57, 18, 1, 0, 0, 0, 58, 59, 5, 63, 0, 0, 
    59, 20, 1, 0, 0, 0, 60, 61, 5, 42, 0, 0, 61, 22, 1, 0, 0, 0, 62, 63, 
    5, 40, 0, 0, 63, 24, 1, 0, 0, 0, 64, 65, 5, 41, 0, 0, 65, 26, 1, 0, 
    0, 0, 66, 67, 5, 64, 0, 0, 67, 28, 1, 0, 0, 0, 68, 70, 7, 0, 0, 0, 69, 
    68, 1, 0, 0, 0, 70, 71, 1, 0, 0, 0, 71, 69, 1, 0, 0, 0, 71, 72, 1, 0, 
    0, 0, 72, 30, 1, 0, 0, 0, 73, 75, 7, 1, 0, 0, 74, 73, 1, 0, 0, 0, 75, 
    76, 1, 0, 0, 0, 76, 74, 1, 0, 0, 0, 76, 77, 1, 0, 0, 0, 77, 32, 1, 0, 
    0, 0, 78, 80, 7, 2, 0, 0, 79, 78, 1, 0, 0, 0, 80, 81, 1, 0, 0, 0, 81, 
    79, 1, 0, 0, 0, 81, 82, 1, 0, 0, 0, 82, 83, 1, 0, 0, 0, 83, 84, 6, 16, 
    0, 0, 84, 34, 1, 0, 0, 0, 4, 0, 71, 76, 81, 1, 6, 0, 0
];