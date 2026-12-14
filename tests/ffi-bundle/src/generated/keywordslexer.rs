// Generated from KeywordsLexer.g4 by dbt-antlr 0.17
use dbt_antlr_runtime::prelude::*;
use dbt_antlr_runtime::atn::LexerATNSimulatorManager as ATNSimulatorManager;

dbt_antlr_runtime::check_version!("0","17");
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
static _ATN: LazyLock<ATN> = LazyLock::new(|| {
    CompactATNDeserializer::new()
        .deserialize(_serializedATN)
        .expect("invalid compact lexer ATN")
});
static _serializedATN: &[u8] = b"\
    ATN\x01\0\x1ah\r\x04\x07\x02\x08\x01\xc2\x01\x19\x03\x12\x01\x03\0\
    \x13\0\x01\x14\0\x02D\0:\0\x04\x02\x04\x04\x04\x06\x04\x1a\x04\x08\
    \x04\n\x04\x0c\x04\x0e\x04\x10\x04\x12\x04\x14\x04\x16\x04\x18f\x01\
    \n\x01\x04\x01\x08\x01\x0c\x01\x10\x01\x14\x01\x18\x01\x1c\x01\x20\
    \x01$\x01(F\x03\x01*\x01.\x012\"\x02\x014\x07\"\x02\x01<\x07\"\x02\
    \x01F\x07\"\x02\x01L\x07\"\x02\x01V\x07\"\x02\x01\\\x07\"\x02\x01d\
    \x07\"\x02\x01v\x07\"\x02\x01\x84\x01\x07\"\x02\x01\x86\x01\x07\"\
    \x02\x01\x8a\x01\x07\"\x02\x01\x8e\x01\x07\"\x02\x01\x94\x01\x07!\
    \x17\x15\xc6\x01\x01\x15\xd8\x01\x01\x15\xc2\x01\x01\x15\xe6\x01\x01\
    \x15\xe6\x01\x01\x01;!\x02\x15\xd8\x01\x01\x15\xc2\x01\x01\x15\xda\
    \x01\x01\x15\xc4\x01\x01\x15\xc8\x01\x01\x15\xc2\x01\x01\x01E!\x02\
    \x15\xc4\x01\x01\x15\xde\x01\x01\x15\xde\x01\x01\x15\xda\x01\x01\x01\
    K!\x02\x15\xca\x01\x01\x15\xdc\x01\x01\x15\xc8\x01\x01\x11\x01\x16\
    \x06\0\x01\x01S!\x02\x07\x04\0\x04\x02\x01\x01\x08\x11K\x02\x01\x03\
    \x11\x0c\x01\x01Y!\x02\x07\x04\x01\x04\x02\x01\x01\x08\x11K\x02\x01\
    \x03\x11\x0c\x01\x11\x01\x16\n\x02\x01\x01c!\x02\x15^\x01\x15^\x01\
    \x01\x08\x01\x08\x04\x02\x05\x02\x01\x01\x08\x01\x06J\x02\x01\x03\
    \x11\x0c\x02\x01\x04\t\x01\x03\x01\x16\x0c\x04\x01\x01u!\x02\x05\x08\
    F\x01\x08\x04\x02\x05\x02\x01\x01\x08\x01\x06J\x02\x01\x03\x11\x0c\
    \x02\x01\x04\t\x01\x03\x01\x16\x0e\x06\x01\x01\x83\x01!\x02\x15B\x01\
    \x16\x10\x08\x01\x01\x85\x01!\x02\x15D\x01\x11\x01\x16\x12\n\x01\x01\
    \x89\x01!\x02\x15D\x01\x11\x01\x16\x14\x0c\x01\x01\x8d\x01!\x02\x15\
    \xb8\x01\x01\x19\x01\x16\x16\x0e\x01\x01\x91\x01!\x02\x08\x04\x03\
    \x04\x02\x01\x01\x08\x11K\x02\x01\x03\x11\x0c\x01\x01\x97\x01\0\x02l\
    \n\x14\x12.\0\x01\x07\x01\x06\0\x02\0\x04\x01\x10\0\x05\x02\x04\x01\
    \x16\x02";