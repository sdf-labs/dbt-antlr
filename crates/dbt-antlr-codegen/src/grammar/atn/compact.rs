// SPDX-License-Identifier: BSD-3-Clause
// Copyright (c) 2026 Konstantin Vyatkin
//! Writer for the compact binary ATN byte format.
//!
//! Generated parsers and lexers embed one compact byte stream and decode it
//! with `CompactATNDeserializer` in `dbt-antlr-runtime`. The wire format
//! layout is documented in `dbt_antlr_runtime::atn::atn_compact_deserializer`.

use std::collections::HashMap;

use dbt_antlr_runtime::atn::ATN;
use dbt_antlr_runtime::atn::atn_state::{
    ATNState, ATNStateType, LoopEndState, RuleStartState, StarLoopEntryState,
};
use dbt_antlr_runtime::atn::atn_type::ATNType;
use dbt_antlr_runtime::atn::lexer_action::LexerAction;
use dbt_antlr_runtime::atn::transition::{
    ActionTransition, AtomTransition, PrecedencePredicateTransition, PredicateTransition,
    RangeTransition, RuleTransition, Transition, TransitionType,
};
use dbt_antlr_runtime::interval_set::IntervalSet;

const COMPACT_ATN_MAGIC: [u8; 3] = *b"ATN";
const COMPACT_ATN_VERSION: u8 = 1;

const GRAMMAR_TYPE_LEXER: u8 = 0;
const GRAMMAR_TYPE_PARSER: u8 = 1;

const STATE_FLAG_PRIMARY: u8 = 1 << 4;
const STATE_FLAG_RULE_CHANGED: u8 = 1 << 5;
const STATE_FLAG_EXPLICIT_EDGE_COUNT: u8 = 1 << 6;
const STATE_FLAG_PRECEDENCE_DECISION: u8 = 1 << 7;

const TRANSITION_FLAG_NEXT_STATE: u8 = 1 << 4;
const TRANSITION_FLAG_EXTRA: u8 = 1 << 5;

type SetKey = Vec<(i32, i32)>;
type SetIndexMap = HashMap<SetKey, u32>;
/// Serializes a compiled parser or lexer ATN into the compact binary byte format.
pub(crate) fn encode_compact_atn(atn: &ATN) -> Vec<u8> {
    let is_lexer = atn.grammar_type == ATNType::Lexer;
    let (sets, set_indices) = collect_sets(atn);
    let mut out = Vec::with_capacity(atn.states_count() * 6);

    out.extend_from_slice(&COMPACT_ATN_MAGIC);
    out.push(COMPACT_ATN_VERSION);
    out.push(if is_lexer {
        GRAMMAR_TYPE_LEXER
    } else {
        GRAMMAR_TYPE_PARSER
    });
    write_biased_i32(atn.max_token_type, &mut out);
    write_uvarint(compact_u32(atn.states_count()), &mut out);
    write_uvarint(compact_u32(atn.rule_to_start_state.len()), &mut out);
    write_uvarint(compact_u32(sets.len()), &mut out);
    write_uvarint(compact_u32(atn.decision_to_state.len()), &mut out);
    if is_lexer {
        write_uvarint(compact_u32(atn.mode_to_start_state.len()), &mut out);
        write_uvarint(compact_u32(atn.lexer_actions.len()), &mut out);
    }

    encode_sets(&sets, &mut out);
    encode_rules(atn, is_lexer, &mut out);
    encode_states_and_edges(atn, &set_indices, &mut out);
    encode_decisions(atn, &mut out);

    if is_lexer {
        encode_modes(atn, &mut out);
        encode_lexer_actions(&atn.lexer_actions, &mut out);
    }

    out
}

fn collect_sets(atn: &ATN) -> (Vec<&IntervalSet>, SetIndexMap) {
    let mut sets = Vec::new();
    let mut indices = HashMap::new();
    for state in atn.iter_states() {
        if state.state_type() == ATNStateType::RuleStop {
            continue;
        }
        for transition in state.get_transitions() {
            if !matches!(
                transition.transition_type(),
                TransitionType::Set | TransitionType::NotSet
            ) {
                continue;
            }
            let set = transition
                .get_label()
                .expect("set transition has a set payload");
            let key = set_key(set);
            indices.entry(key).or_insert_with(|| {
                let id = compact_u32(sets.len());
                sets.push(set);
                id
            });
        }
    }
    (sets, indices)
}

fn set_key(set: &IntervalSet) -> Vec<(i32, i32)> {
    set.as_slice()
        .iter()
        .map(|interval| (interval.a, interval.b))
        .collect()
}

fn encode_sets(sets: &[&IntervalSet], out: &mut Vec<u8>) {
    for set in sets {
        let intervals = set.as_slice();
        write_uvarint(compact_u32(intervals.len()), out);
        let mut prev_stop: Option<i64> = None;
        for interval in intervals {
            match prev_stop {
                None => write_biased_i32(interval.a, out),
                Some(prev) => {
                    let gap = u32::try_from(i64::from(interval.a) - prev)
                        .expect("interval set ranges are strictly ascending");
                    assert!(
                        gap >= 2,
                        "interval set ranges are disjoint and non-adjacent"
                    );
                    write_uvarint(gap, out);
                }
            }
            let len = u32::try_from(i64::from(interval.b) - i64::from(interval.a))
                .expect("interval start does not exceed stop");
            write_uvarint(len, out);
            prev_stop = Some(i64::from(interval.b));
        }
    }
}

fn encode_rules(atn: &ATN, is_lexer: bool, out: &mut Vec<u8>) {
    let mut prev_start: i64 = 0;
    for (index, start) in atn.rule_to_start_state.iter().enumerate() {
        let start_num = i64::from(start.get_state_number());
        write_svarint(delta_i32(start_num - prev_start), out);
        prev_start = start_num;
        if is_lexer {
            write_biased_i32(atn.rule_to_token_type[index], out);
        }
    }
}

fn encode_states_and_edges(atn: &ATN, set_indices: &SetIndexMap, out: &mut Vec<u8>) {
    let mut prev_rule: i64 = 0;
    for (src, state) in atn.iter_states().enumerate() {
        let kind = u8::try_from(state.get_state_type_id()).expect("valid state type id");
        let is_rule_stop = state.state_type() == ATNStateType::RuleStop;
        let transitions = if is_rule_stop {
            &[][..]
        } else {
            state.get_transitions()
        };

        let primary = match state.state_type() {
            ATNStateType::RuleStart => state
                .try_as::<RuleStartState>()
                .is_some_and(|rule_start| rule_start.is_left_recursive),
            _ => state.is_nongreedy_decision() == Some(true),
        };
        let precedence = state
            .try_as::<StarLoopEntryState>()
            .is_some_and(|entry| entry.is_precedence);
        let rule_index = i64::from(state.get_rule_index());
        let rule_changed = rule_index != prev_rule;
        let explicit_edge_count = !is_rule_stop && transitions.len() != 1;

        let mut tag = kind;
        if primary {
            tag |= STATE_FLAG_PRIMARY;
        }
        if rule_changed {
            tag |= STATE_FLAG_RULE_CHANGED;
        }
        if explicit_edge_count {
            tag |= STATE_FLAG_EXPLICIT_EDGE_COUNT;
        }
        if precedence {
            tag |= STATE_FLAG_PRECEDENCE_DECISION;
        }
        out.push(tag);

        if rule_changed {
            write_svarint(delta_i32(rule_index - prev_rule), out);
            prev_rule = rule_index;
        }

        encode_state_link(state, src, out);

        if explicit_edge_count {
            write_uvarint(compact_u32(transitions.len()), out);
        }

        for transition in transitions {
            encode_transition(atn, transition, src, set_indices, out);
        }
    }
}

fn encode_state_link(state: &ATNState, src: usize, out: &mut Vec<u8>) {
    match state.state_type() {
        ATNStateType::BasicBlockStart
        | ATNStateType::PlusBlockStart
        | ATNStateType::StarBlockStart => {
            let link = state
                .get_decision_end_state()
                .map_or(-1, |end| end.get_state_number());
            write_svarint(delta_i32(i64::from(link) - src as i64), out);
        }
        ATNStateType::LoopEnd => {
            let link = state
                .try_as::<LoopEndState>()
                .map_or(-1, |loop_end| loop_end.loop_back_state.get_state_number());
            write_svarint(delta_i32(i64::from(link) - src as i64), out);
        }
        _ => {}
    }
}

fn encode_transition(
    atn: &ATN,
    transition: &Transition,
    src: usize,
    set_indices: &SetIndexMap,
    out: &mut Vec<u8>,
) {
    let kind = transition.transition_type();
    if matches!(kind, TransitionType::Rule) {
        let rule = transition
            .try_as::<RuleTransition>()
            .expect("rule transition has rule payload");
        let rule_index = usize::try_from(rule.rule_index()).expect("rule index is not negative");
        assert_eq!(
            transition.get_target().get_state_number(),
            atn.rule_to_start_state[rule_index].get_state_number(),
            "rule transition target must match rule start state",
        );
        let follow = i64::from(rule.follow_state.get_state_number());
        let next_state = follow == src as i64 + 1;
        let has_prec = rule.precedence() != 0;
        let mut tag = 3u8;
        if next_state {
            tag |= TRANSITION_FLAG_NEXT_STATE;
        }
        if has_prec {
            tag |= TRANSITION_FLAG_EXTRA;
        }
        out.push(tag);
        write_uvarint(compact_u32(rule_index), out);
        if !next_state {
            write_svarint(delta_i32(follow - src as i64), out);
        }
        if has_prec {
            write_svarint(rule.precedence(), out);
        }
        return;
    }

    let kind_u8 = match kind {
        TransitionType::Epsilon => 1,
        TransitionType::Range => 2,
        TransitionType::Rule => unreachable!("handled above"),
        TransitionType::Predicate => 4,
        TransitionType::Atom => 5,
        TransitionType::Action => 6,
        TransitionType::Set => 7,
        TransitionType::NotSet => 8,
        TransitionType::Wildcard => 9,
        TransitionType::PrecedencePredicate => 10,
    };
    let target = i64::from(transition.get_target().get_state_number());
    let next_state = target == src as i64 + 1;
    let extra = match kind {
        TransitionType::Predicate => transition
            .try_as::<PredicateTransition>()
            .expect("predicate transition has predicate payload")
            .is_ctx_dependent(),
        TransitionType::Action => {
            transition
                .try_as::<ActionTransition>()
                .expect("action transition has action payload")
                .is_ctx_dependent
        }
        _ => false,
    };

    let mut tag = kind_u8;
    if next_state {
        tag |= TRANSITION_FLAG_NEXT_STATE;
    }
    if extra {
        tag |= TRANSITION_FLAG_EXTRA;
    }
    out.push(tag);
    if !next_state {
        write_svarint(delta_i32(target - src as i64), out);
    }

    match kind {
        TransitionType::Epsilon | TransitionType::Wildcard => {}
        TransitionType::Range => {
            let range = transition
                .try_as::<RangeTransition>()
                .expect("range transition has range payload");
            write_biased_i32(range.start(), out);
            let len = u32::try_from(i64::from(range.stop()) - i64::from(range.start()))
                .expect("range start does not exceed stop");
            write_uvarint(len, out);
        }
        TransitionType::Predicate => {
            let predicate = transition
                .try_as::<PredicateTransition>()
                .expect("predicate transition has predicate payload");
            write_biased_i32(predicate.rule_index(), out);
            write_biased_i32(predicate.pred_index(), out);
        }
        TransitionType::Atom => {
            let atom = transition
                .try_as::<AtomTransition>()
                .expect("atom transition has atom payload");
            write_biased_i32(atom.label(), out);
        }
        TransitionType::Action => {
            let action = transition
                .try_as::<ActionTransition>()
                .expect("action transition has action payload");
            write_biased_i32(action.rule_index(), out);
            write_biased_i32(action.action_index(), out);
        }
        TransitionType::Set | TransitionType::NotSet => {
            let set = transition
                .get_label()
                .expect("set transition has a set payload");
            let set_index = set_indices[&set_key(set)];
            write_uvarint(set_index, out);
        }
        TransitionType::PrecedencePredicate => {
            let precedence = transition
                .try_as::<PrecedencePredicateTransition>()
                .expect("precedence transition has precedence payload");
            write_svarint(precedence.precedence(), out);
        }
        TransitionType::Rule => unreachable!("handled above"),
    }
}

fn encode_decisions(atn: &ATN, out: &mut Vec<u8>) {
    let mut prev: i64 = 0;
    for decision in &atn.decision_to_state {
        let num = i64::from(decision.get_state_number());
        write_svarint(delta_i32(num - prev), out);
        prev = num;
    }
}

fn encode_modes(atn: &ATN, out: &mut Vec<u8>) {
    for mode_start in &atn.mode_to_start_state {
        let num = u32::try_from(mode_start.get_state_number()).expect("mode start is not negative");
        write_uvarint(num, out);
    }
}

fn encode_lexer_actions(actions: &[LexerAction], out: &mut Vec<u8>) {
    for action in actions {
        match *action {
            LexerAction::Channel(channel) => {
                out.push(0);
                write_biased_i32(channel, out);
            }
            LexerAction::Custom {
                rule_index,
                action_index,
            } => {
                out.push(1);
                write_biased_i32(rule_index, out);
                write_biased_i32(action_index, out);
            }
            LexerAction::Mode(mode) => {
                out.push(2);
                write_biased_i32(mode, out);
            }
            LexerAction::More => out.push(3),
            LexerAction::PopMode => out.push(4),
            LexerAction::PushMode(mode) => {
                out.push(5);
                write_biased_i32(mode, out);
            }
            LexerAction::Skip => out.push(6),
            LexerAction::Type(ttype) => {
                out.push(7);
                write_biased_i32(ttype, out);
            }
            LexerAction::IndexedCustom { .. } => {
                unreachable!("position-fixed actions have no ATN encoding")
            }
        }
    }
}

fn write_uvarint(mut value: u32, out: &mut Vec<u8>) {
    loop {
        let byte = (value & 0x7f) as u8;
        value >>= 7;
        if value != 0 {
            out.push(byte | 0x80);
        } else {
            out.push(byte);
            break;
        }
    }
}

fn write_svarint(value: i32, out: &mut Vec<u8>) {
    let zigzag = ((value << 1) ^ (value >> 31)) as u32;
    write_uvarint(zigzag, out);
}

fn write_biased_i32(value: i32, out: &mut Vec<u8>) {
    let encoded =
        u32::try_from(i64::from(value) + 1).expect("compact ATN biased i32 must be >= -1");
    write_uvarint(encoded, out);
}

fn compact_u32(value: usize) -> u32 {
    let raw = u32::try_from(value).expect("compact ATN count exceeds u32");
    assert!(
        raw < i32::MAX as u32,
        "compact ATN count exceeds i32::MAX - 1"
    );
    raw
}

fn delta_i32(value: i64) -> i32 {
    i32::try_from(value).expect("compact ATN delta exceeds i32")
}

#[cfg(test)]
mod tests {
    use dbt_antlr_runtime::atn::atn_compact_deserializer::CompactATNDeserializer;
    use dbt_antlr_runtime::atn::atn_state::{
        ATNStateRef, BaseATNState, BasicBlockStartState, RuleStartState, RuleStopState,
    };
    use dbt_antlr_runtime::atn::atn_type::ATNType;

    use super::*;

    fn minimal_atn() -> ATN {
        let mut atn = ATN::new(ATNType::Parser, 3);
        atn.alloc_states(3);
        for (number, state) in [
            RuleStartState::create(BaseATNState::new(0, 0, 2), ATNStateRef::invalid(), false),
            BasicBlockStartState::create(
                BaseATNState::new(1, 0, 3),
                -1,
                false,
                ATNStateRef::invalid(),
            ),
            RuleStopState::create(BaseATNState::new(2, 0, 7)),
        ]
        .into_iter()
        .enumerate()
        {
            assert_eq!(state.get_state_number() as usize, number);
            atn.add_state(state);
        }
        let start = atn.make_state_ref(0);
        let stop = atn.make_state_ref(2);
        atn.rule_to_start_state = vec![start];
        atn.rule_to_stop_state = vec![stop];
        atn.get_state_mut(0)
            .try_as_mut::<RuleStartState>()
            .expect("rule start state")
            .stop_state = stop;
        atn.decision_to_state = vec![atn.make_state_ref(1)];
        *atn.get_state_mut(1)
            .get_decision_mut()
            .expect("decision state") = 0;
        atn
    }

    #[test]
    fn minimal_atn_round_trips_through_compact_deserializer() {
        let bytes = encode_compact_atn(&minimal_atn());
        assert_eq!(&bytes[0..3], b"ATN");
        assert_eq!(bytes[3], COMPACT_ATN_VERSION);
        let atn = CompactATNDeserializer::new()
            .deserialize(&bytes)
            .expect("compact ATN deserializes");
        assert_eq!(
            dbt_antlr_runtime::atn::atn_dump::dump_atn(&atn),
            dbt_antlr_runtime::atn::atn_dump::dump_atn(&minimal_atn()),
        );
    }

    #[test]
    fn varint_round_trips_edge_values() {
        for value in [
            i32::MIN,
            -100_000,
            -65,
            -64,
            -1,
            0,
            1,
            63,
            64,
            127,
            128,
            i32::MAX,
        ] {
            let mut buf = Vec::new();
            write_svarint(value, &mut buf);
            let mut raw = 0u32;
            let mut shift = 0u32;
            for &b in &buf {
                raw |= u32::from(b & 0x7f) << shift;
                shift += 7;
            }
            let decoded = ((raw >> 1) as i32) ^ -((raw & 1) as i32);
            assert_eq!(decoded, value);
        }
    }

    #[test]
    fn biased_i32_round_trips_edge_values() {
        for value in [-1, 0, 1, 63, 64, 65, 97, 122, 126, 127, 128, i32::MAX] {
            let mut buf = Vec::new();
            write_biased_i32(value, &mut buf);
            if (-1..=126).contains(&value) {
                assert_eq!(buf.len(), 1, "value {value} fits in 1 byte");
            }
            let mut raw = 0u32;
            let mut shift = 0u32;
            for &b in &buf {
                raw |= u32::from(b & 0x7f) << shift;
                shift += 7;
            }
            let decoded = (raw as i64 - 1) as i32;
            assert_eq!(decoded, value);
        }
    }
}
