//! Integration tests for `ParserInterpreter` and `LexerInterpreter`:
//! driving bare deserialized ATNs through the standard parser/lexer
//! frameworks without generated code.
//!
//! Test fixtures are copied from `tests/gen/simplelrlexer.rs`,
//! `tests/gen/simplelrparser.rs` (grammar: `s: a; a: ID | a ID;` with
//! `ID: [a-z]+; WS: [ \t\r\n]+ -> skip;`) and from a generated `Ambig`
//! grammar (`s: e '!'? EOF; e: ID '!' | ID;`).

mod common;

use dbt_antlr_runtime::atn::atn_compact_deserializer::CompactATNDeserializer;
use dbt_antlr_runtime::common_token_stream::CommonTokenStream;
use dbt_antlr_runtime::error_listener::DiagnosticErrorListener;
use dbt_antlr_runtime::lexer_interpreter::LexerInterpreter;
use dbt_antlr_runtime::parser_interpreter::ParserInterpreter;
use dbt_antlr_runtime::parser_rule_context::ParserRuleContext;
use dbt_antlr_runtime::rule_context::RuleContext;
use dbt_antlr_runtime::token::{Token, TOKEN_EOF};
use dbt_antlr_runtime::token_factory::CommonTokenFactory;
use dbt_antlr_runtime::tree::Tree;
use dbt_antlr_runtime::vocabulary::{Vocabulary, VocabularyImpl};
use dbt_antlr_runtime::{Arena, InputStream, Parser, TokenSource};

use common::CollectingErrorListener;

// ======= SimpleLR fixtures (copied from tests/gen) =======

static SIMPLELR_LEXER_RULE_NAMES: &[&str] = &["ID", "WS"];
static SIMPLELR_PARSER_RULE_NAMES: &[&str] = &["s", "a"];
static SIMPLELR_CHANNEL_NAMES: &[&str] = &["DEFAULT_TOKEN_CHANNEL", "HIDDEN"];
static SIMPLELR_MODE_NAMES: &[&str] = &["DEFAULT_MODE"];

const SIMPLELR_ID: i32 = 1;

fn simplelr_vocabulary() -> Box<dyn Vocabulary> {
    Box::new(VocabularyImpl::new(
        [].iter(),
        [None, Some("ID"), Some("WS")].iter(),
        None,
    ))
}

fn simplelr_lexer_atn() -> &'static dbt_antlr_runtime::atn::ATN {
    const BYTES: &[u8] = b"\
        ATN\x01\0\x04\x0e\x02\x01\x02\x01\x01\x02\x14\0\x16\0\x02\x02\x04\
        \x04f\x01\x02\x11\x01\x06\"\x02\x01\n\x07\"\x02\x01\x0e\x07!\x01\x02\
        \x04\xc2\x01\x19\x04\x02\x01\x01\x08\x11K\x02\x01\x03\x11\x0c\x01\
        \x01\r!\x02\x17\0\x01\x11\x01\x16\x02\0\x01\x01\x11\0\x10\0\x06";
    CompactATNDeserializer::new()
        .deserialize(BYTES)
        .expect("compact SimpleLR lexer ATN deserializes")
        .into_static()
}

fn simplelr_parser_atn() -> &'static dbt_antlr_runtime::atn::ATN {
    const BYTES: &[u8] = b"\
        ATN\x01\x01\x04\x11\x02\0\x01\0\x04\x02\x01\x08\x072\x02\x01\x08\x07\
        !\x01\x13\x01\x01\x01\x07!\x02\x16\x02\x01\x01\x15\x02\x01\x01\n\x01\
        \x1a\x04\x01\x05\x04\x02\x05\x02\x01\x03\x08\x01\x06\xca\x02\x01\x03\
        \x11\x0c\x02\x01\x15\t\x01\x03A\0\x1a";
    CompactATNDeserializer::new()
        .deserialize(BYTES)
        .expect("compact SimpleLR parser ATN deserializes")
        .into_static()
}

// ======= Ambig fixtures (from generated AmbigLexer/AmbigParser) =======

static AMBIG_LEXER_RULE_NAMES: &[&str] = &["T__0", "ID", "WS"];
static AMBIG_PARSER_RULE_NAMES: &[&str] = &["s", "e"];
static AMBIG_CHANNEL_NAMES: &[&str] = &["DEFAULT_TOKEN_CHANNEL", "HIDDEN"];
static AMBIG_MODE_NAMES: &[&str] = &["DEFAULT_MODE"];

fn ambig_vocabulary() -> Box<dyn Vocabulary> {
    Box::new(VocabularyImpl::new(
        [None, Some("'!'")].iter(),
        [None, None, Some("ID"), Some("WS")].iter(),
        None,
    ))
}

fn ambig_lexer_atn() -> &'static dbt_antlr_runtime::atn::ATN {
    const BYTES: &[u8] = b"\
        ATN\x01\0\x06\x15\x03\x02\x03\x01\x01\x01\xc2\x01\x19\x03\x12\x01\
        \x03\0\x13\0\x02\x02\x04\x04\x04\x06f\x01\x03\x11\x01\x06\x01\n\"\
        \x02\x01\x0c\x07\"\x02\x01\x0e\x07\"\x02\x01\x14\x07!\x03\x15B\x01\
        \x01\x0b!\x02\x07\x04\0\x04\x02\x01\x01\x08\x11K\x02\x01\x03\x11\x0c\
        \x01\x01\x11!\x02\x07\x04\x01\x04\x02\x01\x01\x08\x11K\x02\x01\x03\
        \x11\x0c\x01\x11\x01\x16\x04\0\x01\x01\x1b\0\x18\n\0\x06";
    CompactATNDeserializer::new()
        .deserialize(BYTES)
        .expect("compact Ambig lexer ATN deserializes")
        .into_static()
}

fn ambig_parser_atn() -> &'static dbt_antlr_runtime::atn::ATN {
    const BYTES: &[u8] = b"\
        ATN\x01\x01\x06\x10\x02\0\x02\0\x04\x02\x01\x08\x07\"\x02\x01\x16\
        \x07!\x01\x03\x01\x04\x01\x05\x04\x02C\x02\x02\x01\x01\x11\x08\x11\
        \x01\x15\x01\x01\x01\x0f!\x02\x15\x04\x01\x05\x06\x02\x01\x05\x04\
        \x04C\x02\x02\x01\x05\x01\x01\x08\x01\x15A\0\x0c\x0e";
    CompactATNDeserializer::new()
        .deserialize(BYTES)
        .expect("compact Ambig parser ATN deserializes")
        .into_static()
}

// ======= LexerInterpreter tests =======

#[test]
fn lexer_interpreter_tokenizes() {
    Arena::with(|arena| {
        let mut lexer = LexerInterpreter::<_, CommonTokenFactory>::new(
            arena,
            "SimpleLRLexer.g4",
            simplelr_vocabulary(),
            SIMPLELR_LEXER_RULE_NAMES,
            SIMPLELR_CHANNEL_NAMES,
            SIMPLELR_MODE_NAMES,
            simplelr_lexer_atn(),
            InputStream::new("abc def"),
        )
        .expect("lexer ATN is accepted");

        let mut types = Vec::new();
        let mut texts = Vec::new();
        loop {
            let token = lexer.next_token();
            types.push(token.get_token_type());
            texts.push(token.get_text().to_owned());
            if *types.last().unwrap() == TOKEN_EOF {
                break;
            }
        }
        // WS is skipped by a lexer action stored in the ATN
        assert_eq!(types, vec![SIMPLELR_ID, SIMPLELR_ID, TOKEN_EOF]);
        assert_eq!(texts, vec!["abc", "def", "<EOF>"]);
    });
}

#[test]
fn lexer_interpreter_rejects_parser_atn() {
    Arena::with(|arena| {
        let result = LexerInterpreter::<_, CommonTokenFactory>::new(
            arena,
            "SimpleLR.g4",
            simplelr_vocabulary(),
            SIMPLELR_PARSER_RULE_NAMES,
            SIMPLELR_CHANNEL_NAMES,
            SIMPLELR_MODE_NAMES,
            simplelr_parser_atn(),
            InputStream::new("abc"),
        );
        assert!(result.is_err());
    });
}

// ======= ParserInterpreter tests =======

type SimpleLRLexerInterp<'input, 'arena> =
    LexerInterpreter<'input, 'arena, InputStream<'input>, CommonTokenFactory<'input, 'arena>>;

fn simplelr_parser<'input, 'arena>(
    arena: &'arena Arena,
    input: &'input str,
) -> ParserInterpreter<
    'input,
    'arena,
    CommonTokenStream<
        'input,
        'arena,
        SimpleLRLexerInterp<'input, 'arena>,
        CommonTokenFactory<'input, 'arena>,
    >,
    CommonTokenFactory<'input, 'arena>,
> {
    let lexer = LexerInterpreter::new(
        arena,
        "SimpleLRLexer.g4",
        simplelr_vocabulary(),
        SIMPLELR_LEXER_RULE_NAMES,
        SIMPLELR_CHANNEL_NAMES,
        SIMPLELR_MODE_NAMES,
        simplelr_lexer_atn(),
        InputStream::new(input),
    )
    .expect("lexer ATN is accepted");
    let stream = CommonTokenStream::new(lexer);
    ParserInterpreter::new(
        arena,
        "SimpleLR.g4",
        simplelr_vocabulary(),
        SIMPLELR_PARSER_RULE_NAMES,
        simplelr_parser_atn(),
        stream,
    )
}

#[test]
fn parser_interpreter_builds_tree_for_left_recursive_rule() {
    Arena::with(|arena| {
        let mut parser = simplelr_parser(arena, "abc def");
        let tree = parser.parse(0).expect("input parses");

        assert_eq!(tree.get_rule_index(), 0, "root is rule s");
        let a = tree.get_child(0).expect("s has one child");
        assert_eq!(a.get_rule_index(), 1, "child is rule a");
        assert_eq!(
            tree.to_string_tree(SIMPLELR_PARSER_RULE_NAMES),
            "(s (a (a abc) def))"
        );
    });
}

#[test]
fn parser_interpreter_reports_java_format_syntax_error() {
    Arena::with(|arena| {
        let mut parser = simplelr_parser(arena, "");
        let listener = CollectingErrorListener::default();
        let messages = listener.messages.clone();
        parser.remove_error_listeners();
        parser.add_error_listener(Box::new(listener));

        let tree = parser
            .parse(0)
            .expect("error recovery still produces a tree");

        assert_eq!(
            tree.to_string_tree(SIMPLELR_PARSER_RULE_NAMES),
            "(s (a <missing ID>))"
        );
        assert_eq!(
            messages.borrow().as_slice(),
            ["line 1:0 missing ID at '<EOF>'"]
        );
    });
}

// ======= Ambiguity diagnostics and decision override =======

type AmbigLexerInterp<'input, 'arena> =
    LexerInterpreter<'input, 'arena, InputStream<'input>, CommonTokenFactory<'input, 'arena>>;

type AmbigParserInterp<'input, 'arena> = ParserInterpreter<
    'input,
    'arena,
    CommonTokenStream<
        'input,
        'arena,
        AmbigLexerInterp<'input, 'arena>,
        CommonTokenFactory<'input, 'arena>,
    >,
    CommonTokenFactory<'input, 'arena>,
>;

fn ambig_parser<'input, 'arena>(
    arena: &'arena Arena,
    input: &'input str,
) -> AmbigParserInterp<'input, 'arena> {
    let lexer = LexerInterpreter::new(
        arena,
        "AmbigLexer.g4",
        ambig_vocabulary(),
        AMBIG_LEXER_RULE_NAMES,
        AMBIG_CHANNEL_NAMES,
        AMBIG_MODE_NAMES,
        ambig_lexer_atn(),
        InputStream::new(input),
    )
    .expect("lexer ATN is accepted");
    let stream = CommonTokenStream::new(lexer);
    ParserInterpreter::new(
        arena,
        "Ambig.g4",
        ambig_vocabulary(),
        AMBIG_PARSER_RULE_NAMES,
        ambig_parser_atn(),
        stream,
    )
}

#[test]
fn parser_interpreter_ambiguity_diagnostic() {
    Arena::with(|arena| {
        let mut parser = ambig_parser(arena, "x!");
        let listener = CollectingErrorListener::default();
        let messages = listener.messages.clone();
        parser.remove_error_listeners();
        parser.add_error_listener(Box::new(
            DiagnosticErrorListener::<CommonTokenFactory>::new(false),
        ));
        parser.add_error_listener(Box::new(listener));

        let tree = parser.parse(0).expect("input parses");

        // default prediction resolves the ambiguity to the first alternative
        assert_eq!(
            tree.to_string_tree(AMBIG_PARSER_RULE_NAMES),
            "(s (e x !) <EOF>)"
        );
        let messages = messages.borrow();
        assert!(
            messages.iter().any(|msg| msg.contains("reportAmbiguity")),
            "expected a reportAmbiguity diagnostic, got: {:?}",
            messages
        );
    });
}

#[test]
fn parser_interpreter_decision_override() {
    Arena::with(|arena| {
        // decision 1 (in rule e, at token index 0) is forced to the second
        // alternative, producing the other ambiguous parse tree
        let mut parser = ambig_parser(arena, "x!");
        parser.remove_error_listeners();
        parser.add_decision_override(1, 0, 2);

        let tree = parser.parse(0).expect("input parses");

        assert_eq!(
            tree.to_string_tree(AMBIG_PARSER_RULE_NAMES),
            "(s (e x) ! <EOF>)"
        );
    });
}
