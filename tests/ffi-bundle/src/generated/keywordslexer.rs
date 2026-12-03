// Generated from KeywordsLexer.g4 by dbt-antlr 0.14
use dbt_antlr_runtime::prelude::*;
use dbt_antlr_runtime::atn::atn_simulator::LexerATNSimulatorManager as ATNSimulatorManager;

dbt_antlr_runtime::check_version!("0","14");
pub const CLASS:i32=1; 
pub const LAMBDA:i32=2; 
pub const BOOM:i32=3; 
pub const ID:i32=4; 
pub const WS:i32=5; 
pub const COMMENT:i32=6; 
pub const DIRECTIVE:i32=7; 
pub const CRASH:i32=8; 
pub const OPEN:i32=9; 
pub const CLOSE:i32=10; 
pub const ESCAPE:i32=11; 
pub const TEXT:i32=12; 
pub const END:i32=13;

pub const channelNames: [&'static str;1+2] = [
    "DEFAULT_TOKEN_CHANNEL", "HIDDEN", "DIRECTIVES"
];

pub const modeNames: [&'static str;2] = [
    "DEFAULT_MODE", "QUOTED"
];

pub const ruleNames: [&'static str;13] = [
    "CLASS", "LAMBDA", "BOOM", "END", "ID", "WS", "COMMENT", "DIRECTIVE", 
    "CRASH", "OPEN", "CLOSE", "ESCAPE", "TEXT"
];
pub const _LITERAL_NAMES: [Option<&'static str>;14] = [
	None, Some("'class'"), Some("'lambda'"), Some("'boom'"), None, None, None, 
	None, Some("'!'"), None, None, None, None, Some("'end'")
];
pub const _SYMBOLIC_NAMES: [Option<&'static str>;14]  = [
	None, Some("CLASS"), Some("LAMBDA"), Some("BOOM"), Some("ID"), Some("WS"), 
	Some("COMMENT"), Some("DIRECTIVE"), Some("CRASH"), Some("OPEN"), Some("CLOSE"), 
	Some("ESCAPE"), Some("TEXT"), Some("END")
];

static VOCABULARY: LazyLock<Box<dyn Vocabulary>> = LazyLock::new(|| Box::new(VocabularyImpl::new(_LITERAL_NAMES.iter(), _SYMBOLIC_NAMES.iter(), None)));

pub type LexerContext<'input, 'arena> = BaseRuleContext<'input, 'arena, EmptyNodeKind, EmptyCustomRuleContext<'input, 'arena>>;
pub type BaseLexerType<'input, 'arena, Input, TF> = BaseLexer<'input, 'arena, KeywordsLexerActions, Input, TF>;
pub fn lexer_simulator_manager() -> &'static ATNSimulatorManager { &ATN_SIMULATOR_MANAGER }

pub struct KeywordsLexer<'input, 'arena, Input, TF = CommonTokenFactory<'input, 'arena>>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: CharStream<'input>,
{
	base: BaseLexerType<'input, 'arena, Input, TF>,
}

dbt_antlr_runtime::impl_token_source! { KeywordsLexer }
dbt_antlr_runtime::impl_deref! { lexer => KeywordsLexer }

impl<'input, 'arena, Input, TF> KeywordsLexer<'input, 'arena, Input, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
    Input: CharStream<'input>,
{
    pub fn new(arena: &'arena Arena, input: Input) -> Self {
        let actions = KeywordsLexerActions {
        };
        let base = BaseLexerType::new_base_lexer(input, actions, arena);
        Self { base }
    }
}

pub struct KeywordsLexerActions {
}

impl KeywordsLexerActions {
	fn CRASH_action<'input, 'arena, Input, TF>(action_index: i32, recog: &mut BaseLexerType<'input, 'arena, Input, TF>)
	where
	    TF: TokenFactory<'input, 'arena> + 'arena,
	    Input: CharStream<'input>,
	{
		match action_index {
	        0 => {
			 panic!("crash"); 
	        },
			_ => {}
		}
	}
	fn ESCAPE_action<'input, 'arena, Input, TF>(action_index: i32, recog: &mut BaseLexerType<'input, 'arena, Input, TF>)
	where
	    TF: TokenFactory<'input, 'arena> + 'arena,
	    Input: CharStream<'input>,
	{
		match action_index {
	        1 => {
			 let text = recog.get_text()[1..].to_owned(); recog.set_text(text); 
	        },
			_ => {}
		}
	}
}

dbt_antlr_runtime::impl_lexer_recog! { KeywordsLexerActions, "KeywordsLexer.g4"; action { 8 => CRASH_action,
11 => ESCAPE_action, } }

static ATN_SIMULATOR_MANAGER: LazyLock<ATNSimulatorManager> = LazyLock::new(|| ATNSimulatorManager::new(&_ATN));
static _ATN: LazyLock<ATN> =
    LazyLock::new(|| ATNDeserializer::new(None).deserialize(&mut _serializedATN.iter()));
static _serializedATN: [i32; 953] = [
    4, 0, 13, 104, 6, -1, 6, -1, 2, 0, 7, 0, 2, 1, 7, 1, 2, 2, 7, 2, 2, 
    3, 7, 3, 2, 4, 7, 4, 2, 5, 7, 5, 2, 6, 7, 6, 2, 7, 7, 7, 2, 8, 7, 8, 
    2, 9, 7, 9, 2, 10, 7, 10, 2, 11, 7, 11, 2, 12, 7, 12, 1, 0, 1, 0, 1, 
    0, 1, 0, 1, 0, 1, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 
    1, 2, 1, 2, 1, 2, 1, 2, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 4, 4, 
    4, 54, 8, 4, 11, 4, 12, 4, 55, 1, 5, 4, 5, 59, 8, 5, 11, 5, 12, 5, 60, 
    1, 5, 1, 5, 1, 6, 1, 6, 1, 6, 1, 6, 5, 6, 69, 8, 6, 10, 6, 12, 6, 72, 
    9, 6, 1, 6, 1, 6, 1, 7, 1, 7, 5, 7, 78, 8, 7, 10, 7, 12, 7, 81, 9, 7, 
    1, 7, 1, 7, 1, 8, 1, 8, 1, 8, 1, 9, 1, 9, 1, 9, 1, 9, 1, 10, 1, 10, 
    1, 10, 1, 10, 1, 11, 1, 11, 1, 11, 1, 11, 1, 12, 4, 12, 101, 8, 12, 
    11, 12, 12, 12, 102, 0, 0, 13, 2, 1, 4, 2, 6, 3, 8, 13, 10, 4, 12, 5, 
    14, 6, 16, 7, 18, 8, 20, 9, 22, 10, 24, 11, 26, 12, 2, 0, 1, 4, 1, 0, 
    97, 122, 3, 0, 9, 10, 13, 13, 32, 32, 1, 0, 10, 10, 2, 0, 34, 34, 92, 
    92, 107, 0, 2, 1, 0, 0, 0, 0, 4, 1, 0, 0, 0, 0, 6, 1, 0, 0, 0, 0, 8, 
    1, 0, 0, 0, 0, 10, 1, 0, 0, 0, 0, 12, 1, 0, 0, 0, 0, 14, 1, 0, 0, 0, 
    0, 16, 1, 0, 0, 0, 0, 18, 1, 0, 0, 0, 0, 20, 1, 0, 0, 0, 1, 22, 1, 0, 
    0, 0, 1, 24, 1, 0, 0, 0, 1, 26, 1, 0, 0, 0, 2, 28, 1, 0, 0, 0, 4, 34, 
    1, 0, 0, 0, 6, 41, 1, 0, 0, 0, 8, 46, 1, 0, 0, 0, 10, 53, 1, 0, 0, 0, 
    12, 58, 1, 0, 0, 0, 14, 64, 1, 0, 0, 0, 16, 75, 1, 0, 0, 0, 18, 84, 
    1, 0, 0, 0, 20, 87, 1, 0, 0, 0, 22, 91, 1, 0, 0, 0, 24, 95, 1, 0, 0, 
    0, 26, 100, 1, 0, 0, 0, 28, 29, 5, 99, 0, 0, 29, 30, 5, 108, 0, 0, 30, 
    31, 5, 97, 0, 0, 31, 32, 5, 115, 0, 0, 32, 33, 5, 115, 0, 0, 33, 3, 
    1, 0, 0, 0, 34, 35, 5, 108, 0, 0, 35, 36, 5, 97, 0, 0, 36, 37, 5, 109, 
    0, 0, 37, 38, 5, 98, 0, 0, 38, 39, 5, 100, 0, 0, 39, 40, 5, 97, 0, 0, 
    40, 5, 1, 0, 0, 0, 41, 42, 5, 98, 0, 0, 42, 43, 5, 111, 0, 0, 43, 44, 
    5, 111, 0, 0, 44, 45, 5, 109, 0, 0, 45, 7, 1, 0, 0, 0, 46, 47, 5, 101, 
    0, 0, 47, 48, 5, 110, 0, 0, 48, 49, 5, 100, 0, 0, 49, 50, 1, 0, 0, 0, 
    50, 51, 6, 3, 0, 0, 51, 9, 1, 0, 0, 0, 52, 54, 7, 0, 0, 0, 53, 52, 1, 
    0, 0, 0, 54, 55, 1, 0, 0, 0, 55, 53, 1, 0, 0, 0, 55, 56, 1, 0, 0, 0, 
    56, 11, 1, 0, 0, 0, 57, 59, 7, 1, 0, 0, 58, 57, 1, 0, 0, 0, 59, 60, 
    1, 0, 0, 0, 60, 58, 1, 0, 0, 0, 60, 61, 1, 0, 0, 0, 61, 62, 1, 0, 0, 
    0, 62, 63, 6, 5, 1, 0, 63, 13, 1, 0, 0, 0, 64, 65, 5, 47, 0, 0, 65, 
    66, 5, 47, 0, 0, 66, 70, 1, 0, 0, 0, 67, 69, 8, 2, 0, 0, 68, 67, 1, 
    0, 0, 0, 69, 72, 1, 0, 0, 0, 70, 68, 1, 0, 0, 0, 70, 71, 1, 0, 0, 0, 
    71, 73, 1, 0, 0, 0, 72, 70, 1, 0, 0, 0, 73, 74, 6, 6, 2, 0, 74, 15, 
    1, 0, 0, 0, 75, 79, 5, 35, 0, 0, 76, 78, 8, 2, 0, 0, 77, 76, 1, 0, 0, 
    0, 78, 81, 1, 0, 0, 0, 79, 77, 1, 0, 0, 0, 79, 80, 1, 0, 0, 0, 80, 82, 
    1, 0, 0, 0, 81, 79, 1, 0, 0, 0, 82, 83, 6, 7, 3, 0, 83, 17, 1, 0, 0, 
    0, 84, 85, 5, 33, 0, 0, 85, 86, 6, 8, 4, 0, 86, 19, 1, 0, 0, 0, 87, 
    88, 5, 34, 0, 0, 88, 89, 1, 0, 0, 0, 89, 90, 6, 9, 5, 0, 90, 21, 1, 
    0, 0, 0, 91, 92, 5, 34, 0, 0, 92, 93, 1, 0, 0, 0, 93, 94, 6, 10, 6, 
    0, 94, 23, 1, 0, 0, 0, 95, 96, 5, 92, 0, 0, 96, 97, 9, 0, 0, 0, 97, 
    98, 6, 11, 7, 0, 98, 25, 1, 0, 0, 0, 99, 101, 8, 3, 0, 0, 100, 99, 1, 
    0, 0, 0, 101, 102, 1, 0, 0, 0, 102, 100, 1, 0, 0, 0, 102, 103, 1, 0, 
    0, 0, 103, 27, 1, 0, 0, 0, 7, 0, 1, 55, 60, 70, 79, 102, 8, 7, -1, 0, 
    6, 0, 0, 0, 1, 0, 0, 2, 0, 1, 8, 0, 5, 1, 0, 4, 0, 0, 1, 11, 1
];