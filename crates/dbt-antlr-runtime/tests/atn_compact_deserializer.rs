//! Tests for the compact binary ATN deserializer and the normalized ATN dump.

use dbt_antlr_runtime::atn::atn_compact_deserializer::{CompactATNDeserializer, CompactATNError};
use dbt_antlr_runtime::atn::atn_dump::dump_atn;

/// Encodes a minimal two-rule parser ATN:
/// - rule 0: state 0 (RuleStart) -> rule(1, follow=1) -> state 3; state 1 (Basic) -> atom(7) -> state 2 (RuleStop)
/// - rule 1: state 3 (RuleStart) -> epsilon -> state 4 (RuleStop)
fn sample_parser_bytes() -> Vec<u8> {
    vec![
        b'A', b'T', b'N', 1, // magic + version
        1, // parser
        8, // max_token_type = 7 (biased: 7 + 1 = 8)
        5, // state_count = 5
        2, // rule_count = 2
        0, // set_count = 0
        0, // decision_count = 0
        // rule starts (zigzag deltas from 0): 0, +3
        0, 6,
        // state 0: RuleStart (2), rule=0 (unchanged), edges=1
        2, // edge: Rule (3) | NEXT_STATE (0x10), rule_index=1 (follow=0+1=1)
        0x13, 1,
        // state 1: Basic (1), rule=0 (unchanged), edges=1
        1, // edge: Atom (5) | NEXT_STATE (0x10), label=7 (biased: 8)
        0x15, 8, // state 2: RuleStop (7), rule=0 (unchanged), implicit 0 edges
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
    // Replace state 1's Atom edge (0x15, 8) with Atom without NEXT_STATE and delta=+9 -> target=10.
    bytes.splice(16..18, [0x05, 18, 8]);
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

#[test]
fn rejects_count_too_large() {
    // state_count = i32::MAX (0x7fff_ffff -> LEB128: ff ff ff ff 07)
    let bytes = vec![
        b'A', b'T', b'N', 1, 1, 1, 0xff, 0xff, 0xff, 0xff, 0x07, 0, 0, 0,
    ];
    let err = CompactATNDeserializer::new()
        .deserialize(&bytes)
        .unwrap_err();
    assert_eq!(
        err,
        CompactATNError::CountTooLarge {
            what: "state count",
            count: i32::MAX as u32,
        }
    );
}

#[test]
fn rejects_inflated_header_count_without_allocating() {
    // state_count = 100_000 (a0 8d 06), rule_count = 0, set_count = 0, decision_count = 0
    let bytes = vec![b'A', b'T', b'N', 1, 1, 1, 0xa0, 0x8d, 0x06, 0, 0, 0];
    let err = CompactATNDeserializer::new()
        .deserialize(&bytes)
        .unwrap_err();
    assert_eq!(err, CompactATNError::UnexpectedEof);
}

#[test]
fn rejects_biased_i32_overflow() {
    // max_token_type raw = i32::MAX as u32 + 2 (0x8000_0001 -> LEB128: 81 80 80 80 08)
    let bytes = vec![b'A', b'T', b'N', 1, 1, 0x81, 0x80, 0x80, 0x80, 0x08];
    let err = CompactATNDeserializer::new()
        .deserialize(&bytes)
        .unwrap_err();
    assert_eq!(err, CompactATNError::VarintOverflow);
}

#[test]
fn rejects_adjacent_set_intervals() {
    // 1 set with 2 adjacent intervals: [1..=2] (start=1 -> biased 2, len=1) and gap=1 (start=3)
    let bytes = vec![
        b'A', b'T', b'N', 1, 1, 10, // max_token_type = 9
        2, 1, 1, 0, // states=2, rules=1, sets=1, decisions=0
        2, 2, 1, 1, 0, // set 0: count=2, first=(biased 2, len 1), second=(gap=1, len=0)
        0, // rule 0 start = 0
        2, 0x17, 0, // state 0: RuleStart -> Set(0) to state 1
        7, // state 1: RuleStop
    ];
    let err = CompactATNDeserializer::new()
        .deserialize(&bytes)
        .unwrap_err();
    assert_eq!(
        err,
        CompactATNError::InvalidRangeBounds { start: 2, stop: 3 }
    );
}

#[test]
fn rejects_missing_rule_stop() {
    // 1 rule, 2 states: RuleStart -> Epsilon -> Basic (no RuleStop for rule 0)
    let bytes = vec![
        b'A', b'T', b'N', 1, 1, 2, // max_token_type = 1
        2, 1, 0, 0, // states=2, rules=1, sets=0, decisions=0
        0, // rule 0 start = 0
        2, 0x11, // state 0: RuleStart -> Epsilon to state 1
        0x41, 0, // state 1: Basic with explicit edge_count=0
    ];
    let err = CompactATNDeserializer::new()
        .deserialize(&bytes)
        .unwrap_err();
    assert_eq!(err, CompactATNError::MissingRuleStop { rule: 0 });
}

#[test]
fn rejects_duplicate_rule_stop() {
    // 1 rule, 3 states: RuleStart -> Epsilon -> RuleStop, plus a second RuleStop in rule 0
    let bytes = vec![
        b'A', b'T', b'N', 1, 1, 2, // max_token_type = 1
        3, 1, 0, 0, // states=3, rules=1, sets=0, decisions=0
        0, // rule 0 start = 0
        2, 0x11, // state 0: RuleStart -> Epsilon to state 1
        7,    // state 1: RuleStop (rule 0)
        7,    // state 2: duplicate RuleStop (rule 0)
    ];
    let err = CompactATNDeserializer::new()
        .deserialize(&bytes)
        .unwrap_err();
    assert_eq!(
        err,
        CompactATNError::DuplicateRuleStop { rule: 0, state: 2 }
    );
}

#[test]
fn rejects_non_decision_state_in_decisions() {
    // 1 rule, 2 states, 1 decision pointing to state 0 (RuleStart, not a decision state)
    let bytes = vec![
        b'A', b'T', b'N', 1, 1, 2, // max_token_type = 1
        2, 1, 0, 1, // states=2, rules=1, sets=0, decisions=1
        0, // rule 0 start = 0
        2, 0x11, // state 0: RuleStart -> Epsilon to state 1
        7,    // state 1: RuleStop
        0,    // decision 0 -> state 0 (not a decision state)
    ];
    let err = CompactATNDeserializer::new()
        .deserialize(&bytes)
        .unwrap_err();
    assert_eq!(
        err,
        CompactATNError::UnexpectedStateKind {
            state: 0,
            expected: "decision",
        }
    );
}
