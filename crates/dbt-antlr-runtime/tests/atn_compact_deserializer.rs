//! Tests for the compact binary ATN deserializer and the normalized ATN dump.

use dbt_antlr_runtime::atn::atn_compact_deserializer::{CompactATNDeserializer, CompactATNError};
use dbt_antlr_runtime::atn::atn_dump::dump_atn;

/// Encodes a minimal two-rule parser ATN:
/// - rule 0: state 0 (RuleStart) -> rule(1, follow=1) -> state 3; state 1 (Basic) -> atom(7) -> state 2 (RuleStop)
/// - rule 1: state 3 (RuleStart) -> epsilon -> state 4 (RuleStop)
fn sample_parser_bytes() -> Vec<u8> {
    vec![
        b'A', b'T', b'N', 1,  // magic + version
        1,  // parser
        14, // max_token_type = 7 (zigzag: 14)
        5,  // state_count = 5
        2,  // rule_count = 2
        0,  // set_count = 0
        0,  // decision_count = 0
        // rule starts (zigzag deltas from 0): 0, +3
        0, 6,
        // state 0: RuleStart (2), rule=0 (unchanged), edges=1
        2, // edge: Rule (3) | NEXT_STATE (0x10), rule_index=1 (follow=0+1=1)
        0x13, 1,
        // state 1: Basic (1), rule=0 (unchanged), edges=1
        1, // edge: Atom (5) | NEXT_STATE (0x10), label=7 (zigzag: 14)
        0x15, 14, // state 2: RuleStop (7), rule=0 (unchanged), implicit 0 edges
        7,
        // state 3: RuleStart (2) | RULE_CHANGED (0x20), rule_delta=+1 (zigzag: 2), edges=1
        0x22, 2,    // edge: Epsilon (1) | NEXT_STATE (0x10)
        0x11, // state 4: RuleStop (7), rule=1 (unchanged), implicit 0 edges
        7,
    ]
}

const EXPECTED_DUMP: &str = "\
atn grammar_type=PARSER max_token_type=7
rule 0: start=0 stop=2
rule 1: start=3 stop=4
state 0: RuleStart rule=0 stop=2 left_recursive=false
  -> RULE target=3 rule=1 follow=1 precedence=0
state 1: Basic rule=0
  -> ATOM target=2 label=7
state 2: RuleStop rule=0
state 3: RuleStart rule=1 stop=4 left_recursive=false
  -> EPSILON target=4
state 4: RuleStop rule=1
  -> EPSILON target=1
";

#[test]
fn deserializes_minimal_parser_atn() {
    let atn = CompactATNDeserializer::new()
        .deserialize(&sample_parser_bytes())
        .expect("compact ATN deserializes");
    assert_eq!(dump_atn(&atn), EXPECTED_DUMP);
}

#[test]
fn rejects_bad_magic() {
    let mut bytes = sample_parser_bytes();
    bytes[0] = b'X';
    let err = CompactATNDeserializer::new()
        .deserialize(&bytes)
        .unwrap_err();
    assert_eq!(err, CompactATNError::BadMagic);
}

#[test]
fn rejects_unsupported_version() {
    let mut bytes = sample_parser_bytes();
    bytes[3] = 2;
    let err = CompactATNDeserializer::new()
        .deserialize(&bytes)
        .unwrap_err();
    assert_eq!(err, CompactATNError::UnsupportedVersion { found: 2 });
}

#[test]
fn rejects_invalid_grammar_type() {
    let mut bytes = sample_parser_bytes();
    bytes[4] = 9;
    let err = CompactATNDeserializer::new()
        .deserialize(&bytes)
        .unwrap_err();
    assert_eq!(err, CompactATNError::InvalidGrammarType { found: 9 });
}

#[test]
fn rejects_truncated_stream() {
    let bytes = sample_parser_bytes();
    let err = CompactATNDeserializer::new()
        .deserialize(&bytes[..bytes.len() - 1])
        .unwrap_err();
    assert_eq!(err, CompactATNError::UnexpectedEof);
}

#[test]
fn rejects_trailing_bytes() {
    let mut bytes = sample_parser_bytes();
    bytes.push(0);
    let err = CompactATNDeserializer::new()
        .deserialize(&bytes)
        .unwrap_err();
    assert_eq!(err, CompactATNError::TrailingBytes { remaining: 1 });
}

#[test]
fn rejects_invalid_state_kind() {
    let mut bytes = sample_parser_bytes();
    bytes[12] = 13;
    let err = CompactATNDeserializer::new()
        .deserialize(&bytes)
        .unwrap_err();
    assert_eq!(err, CompactATNError::InvalidStateKind { value: 13 });
}

#[test]
fn rejects_unknown_state_flags() {
    let mut bytes = sample_parser_bytes();
    bytes[15] = 0x11; // Basic state with PRIMARY flag
    let err = CompactATNDeserializer::new()
        .deserialize(&bytes)
        .unwrap_err();
    assert_eq!(
        err,
        CompactATNError::UnknownStateFlags {
            state: 1,
            flags: 0x10,
        }
    );
}

#[test]
fn rejects_out_of_bounds_transition_target() {
    let mut bytes = sample_parser_bytes();
    // Replace state 1's Atom edge (0x15, 14) with Atom without NEXT_STATE and delta=+9 -> target=10.
    bytes.splice(16..18, [0x05, 18, 14]);
    let err = CompactATNDeserializer::new()
        .deserialize(&bytes)
        .unwrap_err();
    assert_eq!(
        err,
        CompactATNError::IndexOutOfBounds {
            what: "transition target",
            index: 10,
            count: 5,
        }
    );
}

#[test]
fn rejects_invalid_transition_kind() {
    let mut bytes = sample_parser_bytes();
    bytes[16] = 0x1f;
    let err = CompactATNDeserializer::new()
        .deserialize(&bytes)
        .unwrap_err();
    assert_eq!(err, CompactATNError::InvalidTransitionKind { value: 15 });
}

#[test]
fn rejects_varint_overflow() {
    let bytes = vec![b'A', b'T', b'N', 1, 1, 0xff, 0xff, 0xff, 0xff, 0x10];
    let err = CompactATNDeserializer::new()
        .deserialize(&bytes)
        .unwrap_err();
    assert_eq!(err, CompactATNError::VarintOverflow);
}
