//! Deserializer for the compact binary ATN format.
//!
//! Generated parsers and lexers embed one compact byte stream and decode it
//! with [`CompactATNDeserializer`] into an [`ATN`].

use std::fmt::{self, Formatter};

use crate::atn::atn_state::*;
use crate::atn::atn_type::ATNType;
use crate::atn::lexer_action::{
    LexerAction, LEXER_ACTION_TYPE_CHANNEL, LEXER_ACTION_TYPE_CUSTOM, LEXER_ACTION_TYPE_MODE,
    LEXER_ACTION_TYPE_MORE, LEXER_ACTION_TYPE_POP_MODE, LEXER_ACTION_TYPE_PUSH_MODE,
    LEXER_ACTION_TYPE_SKIP, LEXER_ACTION_TYPE_TYPE,
};
use crate::atn::transition::*;
use crate::atn::ATN;
use crate::interval_set::{IntervalSet, IntervalSetBuf};

const COMPACT_ATN_MAGIC: [u8; 3] = *b"ATN";
const COMPACT_ATN_VERSION: u8 = 1;

const GRAMMAR_TYPE_LEXER: u8 = 0;
const GRAMMAR_TYPE_PARSER: u8 = 1;

const STATE_KIND_MASK: u8 = 0x0f;
const STATE_FLAG_PRIMARY: u8 = 1 << 4;
const STATE_FLAG_RULE_CHANGED: u8 = 1 << 5;
const STATE_FLAG_EXPLICIT_EDGE_COUNT: u8 = 1 << 6;
const STATE_FLAG_PRECEDENCE_DECISION: u8 = 1 << 7;

const TRANSITION_KIND_MASK: u8 = 0x0f;
const TRANSITION_FLAG_NEXT_STATE: u8 = 1 << 4;
const TRANSITION_FLAG_EXTRA: u8 = 1 << 5;
const TRANSITION_RESERVED_MASK: u8 = 0xc0;

/// Failure that occurs when a compact ATN byte stream violates the format.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CompactATNError {
    /// The stream does not start with the `ATN` magic bytes.
    BadMagic,
    /// The format version byte is not supported.
    UnsupportedVersion {
        /// The version byte found in the stream.
        found: u8,
    },
    /// The grammar type byte is not 0 (lexer) or 1 (parser).
    InvalidGrammarType {
        /// The grammar type byte found in the stream.
        found: u8,
    },
    /// The stream ends before all declared records are read.
    UnexpectedEof,
    /// A varint exceeds 32 bits.
    VarintOverflow,
    /// An index points outside its table.
    IndexOutOfBounds {
        /// The table that the index addresses.
        what: &'static str,
        /// The decoded index value.
        index: i64,
        /// The number of valid entries in the table.
        count: usize,
    },
    /// A state tag carries an unknown kind value.
    InvalidStateKind {
        /// The kind value found in the state tag.
        value: u8,
    },
    /// A state tag carries flag bits that do not apply to its kind.
    UnknownStateFlags {
        /// The state number.
        state: usize,
        /// The invalid flag bits.
        flags: u8,
    },
    /// A transition tag carries an unknown kind value.
    InvalidTransitionKind {
        /// The kind value found in the transition tag.
        value: u8,
    },
    /// A transition tag carries reserved or inapplicable flag bits.
    UnknownTransitionFlags {
        /// The source state number.
        state: usize,
        /// The invalid flag bits.
        flags: u8,
    },
    /// A state does not have the kind that its role requires.
    UnexpectedStateKind {
        /// The state number.
        state: usize,
        /// The required kind name.
        expected: &'static str,
    },
    /// An interval or range has bounds outside `i32` or out of order.
    InvalidRangeBounds {
        /// The range start value.
        start: i64,
        /// The range stop value.
        stop: i64,
    },
    /// A lexer action entry carries an unknown action type byte.
    InvalidLexerActionType {
        /// The action type byte found in the stream.
        value: u8,
    },
    /// Unread bytes remain after the last section.
    TrailingBytes {
        /// The number of unread bytes at the end of the stream.
        remaining: usize,
    },
}

impl fmt::Display for CompactATNError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            CompactATNError::BadMagic => write!(f, "bad compact ATN magic bytes"),
            CompactATNError::UnsupportedVersion { found } => {
                write!(
                    f,
                    "unsupported compact ATN version {found}; expected {COMPACT_ATN_VERSION}"
                )
            }
            CompactATNError::InvalidGrammarType { found } => {
                write!(f, "invalid compact ATN grammar type {found}")
            }
            CompactATNError::UnexpectedEof => write!(f, "unexpected end of compact ATN stream"),
            CompactATNError::VarintOverflow => write!(f, "compact ATN varint exceeds 32 bits"),
            CompactATNError::IndexOutOfBounds { what, index, count } => {
                write!(f, "{what} index {index} outside 0..{count}")
            }
            CompactATNError::InvalidStateKind { value } => {
                write!(f, "invalid state kind {value}")
            }
            CompactATNError::UnknownStateFlags { state, flags } => {
                write!(f, "state {state} has invalid flags 0x{flags:02x}")
            }
            CompactATNError::InvalidTransitionKind { value } => {
                write!(f, "invalid transition kind {value}")
            }
            CompactATNError::UnknownTransitionFlags { state, flags } => {
                write!(
                    f,
                    "transition from state {state} has invalid flags 0x{flags:02x}"
                )
            }
            CompactATNError::UnexpectedStateKind { state, expected } => {
                write!(f, "state {state} is not a {expected} state")
            }
            CompactATNError::InvalidRangeBounds { start, stop } => {
                write!(f, "invalid range bounds {start}..={stop}")
            }
            CompactATNError::InvalidLexerActionType { value } => {
                write!(f, "invalid lexer action type {value}")
            }
            CompactATNError::TrailingBytes { remaining } => {
                write!(f, "{remaining} unread trailing bytes in compact ATN stream")
            }
        }
    }
}

impl std::error::Error for CompactATNError {}

/// Deserializer for the compact binary ATN byte format.
#[derive(Debug, Default)]
pub struct CompactATNDeserializer;

impl CompactATNDeserializer {
    /// Creates a new deserializer.
    pub fn new() -> Self {
        CompactATNDeserializer
    }

    /// Builds an [`ATN`] from a compact binary byte stream.
    ///
    /// Returns [`CompactATNError`] when the stream violates the format.
    pub fn deserialize(&self, bytes: &[u8]) -> Result<ATN, CompactATNError> {
        let mut reader = ByteReader::new(bytes);
        let header = read_header(&mut reader)?;

        let grammar_type = if header.is_lexer {
            ATNType::Lexer
        } else {
            ATNType::Parser
        };
        let mut atn = ATN::new(grammar_type, header.max_token_type);
        atn.alloc_states(header.state_count);

        let sets = read_sets(&mut reader, header.set_count)?;
        read_rules(&mut reader, &mut atn, &header)?;
        read_states_and_edges(&mut reader, &mut atn, &header, &sets)?;
        link_rule_stops(&mut atn)?;
        read_decisions(
            &mut reader,
            &mut atn,
            header.decision_count,
            header.state_count,
        )?;

        if header.is_lexer {
            read_modes(&mut reader, &mut atn, header.mode_count, header.state_count)?;
            read_lexer_actions(&mut reader, &mut atn, header.lexer_action_count)?;
        }

        if !reader.is_empty() {
            return Err(CompactATNError::TrailingBytes {
                remaining: reader.remaining(),
            });
        }

        add_rule_return_edges(&mut atn);
        Ok(atn)
    }
}

struct Header {
    is_lexer: bool,
    max_token_type: i32,
    state_count: usize,
    rule_count: usize,
    set_count: usize,
    decision_count: usize,
    mode_count: usize,
    lexer_action_count: usize,
}

fn read_header(reader: &mut ByteReader<'_>) -> Result<Header, CompactATNError> {
    let magic = [reader.read_u8()?, reader.read_u8()?, reader.read_u8()?];
    if magic != COMPACT_ATN_MAGIC {
        return Err(CompactATNError::BadMagic);
    }
    let version = reader.read_u8()?;
    if version != COMPACT_ATN_VERSION {
        return Err(CompactATNError::UnsupportedVersion { found: version });
    }
    let is_lexer = match reader.read_u8()? {
        GRAMMAR_TYPE_LEXER => true,
        GRAMMAR_TYPE_PARSER => false,
        found => return Err(CompactATNError::InvalidGrammarType { found }),
    };
    let max_token_type = reader.read_svarint()?;
    let state_count = reader.read_uvarint()? as usize;
    let rule_count = reader.read_uvarint()? as usize;
    let set_count = reader.read_uvarint()? as usize;
    let decision_count = reader.read_uvarint()? as usize;
    let (mode_count, lexer_action_count) = if is_lexer {
        (
            reader.read_uvarint()? as usize,
            reader.read_uvarint()? as usize,
        )
    } else {
        (0, 0)
    };
    Ok(Header {
        is_lexer,
        max_token_type,
        state_count,
        rule_count,
        set_count,
        decision_count,
        mode_count,
        lexer_action_count,
    })
}

fn read_sets(
    reader: &mut ByteReader<'_>,
    set_count: usize,
) -> Result<Vec<&'static IntervalSet>, CompactATNError> {
    let mut sets = Vec::with_capacity(set_count);
    for _ in 0..set_count {
        let interval_count = reader.read_uvarint()? as usize;
        let mut set = IntervalSetBuf::new();
        let mut prev_stop: Option<i64> = None;
        for _ in 0..interval_count {
            let start = match prev_stop {
                None => i64::from(reader.read_svarint()?),
                Some(prev) => {
                    let gap = i64::from(reader.read_uvarint()?);
                    let a = prev + gap;
                    if gap == 0 || a > i64::from(i32::MAX) {
                        return Err(CompactATNError::InvalidRangeBounds {
                            start: prev,
                            stop: a,
                        });
                    }
                    a
                }
            };
            let len = i64::from(reader.read_uvarint()?);
            let stop = start + len;
            if stop > i64::from(i32::MAX) {
                return Err(CompactATNError::InvalidRangeBounds { start, stop });
            }
            set.add_range(start as i32, stop as i32);
            prev_stop = Some(stop);
        }
        sets.push(set.into_static() as &'static IntervalSet);
    }
    Ok(sets)
}

fn read_rules(
    reader: &mut ByteReader<'_>,
    atn: &mut ATN,
    header: &Header,
) -> Result<(), CompactATNError> {
    atn.rule_to_start_state
        .resize(header.rule_count, ATNStateRef::invalid());
    atn.rule_to_stop_state
        .resize(header.rule_count, ATNStateRef::invalid());
    if header.is_lexer {
        atn.rule_to_token_type.reserve(header.rule_count);
    }

    let mut prev_start: i64 = 0;
    for i in 0..header.rule_count {
        let start = prev_start + i64::from(reader.read_svarint()?);
        let start_idx = check_state_index("rule start state", start, header.state_count)?;
        atn.rule_to_start_state[i] = atn.make_state_ref(start_idx);
        prev_start = start;
        if header.is_lexer {
            atn.rule_to_token_type.push(reader.read_svarint()?);
        }
    }
    Ok(())
}

fn read_states_and_edges(
    reader: &mut ByteReader<'_>,
    atn: &mut ATN,
    header: &Header,
    sets: &[&'static IntervalSet],
) -> Result<(), CompactATNError> {
    let mut prev_rule: i64 = 0;
    for src in 0..header.state_count {
        let tag = reader.read_u8()?;
        let kind_u8 = tag & STATE_KIND_MASK;
        let kind = i32::from(kind_u8);
        if !(ATNSTATE_BASIC..=ATNSTATE_LOOP_END).contains(&kind) {
            return Err(CompactATNError::InvalidStateKind { value: kind_u8 });
        }
        validate_state_flags(src, kind, tag)?;

        let rule_index = if tag & STATE_FLAG_RULE_CHANGED != 0 {
            let next = prev_rule + i64::from(reader.read_svarint()?);
            prev_rule = next;
            next
        } else {
            prev_rule
        };
        if rule_index != -1 {
            check_index("state rule", rule_index, header.rule_count)?;
        }

        let mut state = state_factory(kind, rule_index as i32, src as i32, tag);
        read_state_link(reader, atn, &mut state, kind, src, header.state_count)?;

        if kind == ATNSTATE_RULE_STOP {
            let rule_slot = check_index("rule stop rule", rule_index, header.rule_count)?;
            atn.rule_to_stop_state[rule_slot] = atn.make_state_ref(src as i32);
        } else {
            let edge_count = if tag & STATE_FLAG_EXPLICIT_EDGE_COUNT != 0 {
                reader.read_uvarint()? as usize
            } else {
                1
            };
            for _ in 0..edge_count {
                let transition = read_transition(reader, atn, src, header, sets)?;
                state.add_transition(transition);
            }
        }

        atn.add_state(state);
    }
    Ok(())
}

fn validate_state_flags(state: usize, kind: i32, tag: u8) -> Result<(), CompactATNError> {
    let mut invalid = 0u8;
    if tag & STATE_FLAG_PRIMARY != 0 && !allows_primary_flag(kind) {
        invalid |= STATE_FLAG_PRIMARY;
    }
    if tag & STATE_FLAG_PRECEDENCE_DECISION != 0 && kind != ATNSTATE_STAR_LOOP_ENTRY {
        invalid |= STATE_FLAG_PRECEDENCE_DECISION;
    }
    if tag & STATE_FLAG_EXPLICIT_EDGE_COUNT != 0 && kind == ATNSTATE_RULE_STOP {
        invalid |= STATE_FLAG_EXPLICIT_EDGE_COUNT;
    }
    if invalid != 0 {
        return Err(CompactATNError::UnknownStateFlags {
            state,
            flags: invalid,
        });
    }
    Ok(())
}

fn allows_primary_flag(kind: i32) -> bool {
    matches!(
        kind,
        ATNSTATE_RULE_START
            | ATNSTATE_BLOCK_START
            | ATNSTATE_PLUS_BLOCK_START
            | ATNSTATE_STAR_BLOCK_START
            | ATNSTATE_TOKEN_START
            | ATNSTATE_STAR_LOOP_ENTRY
            | ATNSTATE_PLUS_LOOP_BACK
    )
}

fn read_state_link(
    reader: &mut ByteReader<'_>,
    atn: &ATN,
    state: &mut ATNState,
    kind: i32,
    src: usize,
    state_count: usize,
) -> Result<(), CompactATNError> {
    match kind {
        ATNSTATE_BLOCK_START | ATNSTATE_PLUS_BLOCK_START | ATNSTATE_STAR_BLOCK_START => {
            let link = src as i64 + i64::from(reader.read_svarint()?);
            if link != -1 {
                let target = check_state_index("block end state", link, state_count)?;
                if let Some(slot) = state.get_decision_end_state_mut() {
                    *slot = atn.make_state_ref(target);
                }
            }
        }
        ATNSTATE_LOOP_END => {
            let link = src as i64 + i64::from(reader.read_svarint()?);
            if link != -1 {
                let target = check_state_index("loop back state", link, state_count)?;
                if let Some(LoopEndState {
                    ref mut loop_back_state,
                    ..
                }) = state.try_as_mut()
                {
                    *loop_back_state = atn.make_state_ref(target);
                }
            }
        }
        _ => {}
    }
    Ok(())
}

fn read_transition(
    reader: &mut ByteReader<'_>,
    atn: &ATN,
    src: usize,
    header: &Header,
    sets: &[&'static IntervalSet],
) -> Result<Transition, CompactATNError> {
    let tag = reader.read_u8()?;
    if tag & TRANSITION_RESERVED_MASK != 0 {
        return Err(CompactATNError::UnknownTransitionFlags {
            state: src,
            flags: tag & TRANSITION_RESERVED_MASK,
        });
    }
    let kind_u8 = tag & TRANSITION_KIND_MASK;
    let kind = i32::from(kind_u8);
    let next_state = tag & TRANSITION_FLAG_NEXT_STATE != 0;
    let extra = tag & TRANSITION_FLAG_EXTRA != 0;
    if !(TRANSITION_EPSILON..=TRANSITION_PRECEDENCE).contains(&kind) {
        return Err(CompactATNError::InvalidTransitionKind { value: kind_u8 });
    }
    if extra
        && !matches!(
            kind,
            TRANSITION_RULE | TRANSITION_PREDICATE | TRANSITION_ACTION
        )
    {
        return Err(CompactATNError::UnknownTransitionFlags {
            state: src,
            flags: TRANSITION_FLAG_EXTRA,
        });
    }

    if kind == TRANSITION_RULE {
        let rule_index = reader.read_uvarint()?;
        let rule_slot = check_index(
            "rule transition rule",
            i64::from(rule_index),
            header.rule_count,
        )?;
        let follow = read_state_delta(
            reader,
            src,
            next_state,
            "rule follow state",
            header.state_count,
        )?;
        let precedence = if extra { reader.read_svarint()? } else { 0 };
        return Ok(RuleTransition::create(
            atn.rule_to_start_state[rule_slot],
            atn.make_state_ref(follow),
            rule_index as i32,
            precedence,
        ));
    }

    let target_num = read_state_delta(
        reader,
        src,
        next_state,
        "transition target",
        header.state_count,
    )?;
    let target = atn.make_state_ref(target_num);
    let transition = match kind {
        TRANSITION_EPSILON => EpsilonTransition::create(target, 0),
        TRANSITION_RANGE => {
            let start = reader.read_svarint()?;
            let len = i64::from(reader.read_uvarint()?);
            let stop = i64::from(start) + len;
            if stop > i64::from(i32::MAX) {
                return Err(CompactATNError::InvalidRangeBounds {
                    start: i64::from(start),
                    stop,
                });
            }
            RangeTransition::create(target, start, stop as i32)
        }
        TRANSITION_PREDICATE => {
            let rule_index = reader.read_svarint()?;
            if rule_index != -1 {
                check_index("predicate rule", i64::from(rule_index), header.rule_count)?;
            }
            let pred_index = reader.read_svarint()?;
            PredicateTransition::create(target, extra, rule_index, pred_index)
        }
        TRANSITION_ATOM => {
            let label = reader.read_svarint()?;
            AtomTransition::create(target, label)
        }
        TRANSITION_ACTION => {
            let rule_index = reader.read_svarint()?;
            if rule_index != -1 {
                check_index("action rule", i64::from(rule_index), header.rule_count)?;
            }
            let action_index = reader.read_svarint()?;
            ActionTransition::create(target, extra, rule_index, action_index, 0)
        }
        TRANSITION_SET => {
            let set_index = check_index(
                "set transition set",
                i64::from(reader.read_uvarint()?),
                header.set_count,
            )?;
            SetTransition::create(target, sets[set_index])
        }
        TRANSITION_NOTSET => {
            let set_index = check_index(
                "not-set transition set",
                i64::from(reader.read_uvarint()?),
                header.set_count,
            )?;
            NotSetTransition::create(target, sets[set_index])
        }
        TRANSITION_WILDCARD => WildcardTransition::create(target),
        TRANSITION_PRECEDENCE => {
            let precedence = reader.read_svarint()?;
            PrecedencePredicateTransition::create(target, precedence)
        }
        _ => unreachable!("transition kind was validated"),
    };
    Ok(transition)
}

fn read_state_delta(
    reader: &mut ByteReader<'_>,
    src: usize,
    next_state: bool,
    what: &'static str,
    state_count: usize,
) -> Result<i32, CompactATNError> {
    let index = if next_state {
        src as i64 + 1
    } else {
        src as i64 + i64::from(reader.read_svarint()?)
    };
    check_state_index(what, index, state_count)
}

fn link_rule_stops(atn: &mut ATN) -> Result<(), CompactATNError> {
    for i in 0..atn.rule_to_start_state.len() {
        let start_ref = atn.rule_to_start_state[i];
        if start_ref.state_type() != ATNStateType::RuleStart
            || start_ref.get_rule_index() != i as i32
        {
            return Err(CompactATNError::UnexpectedStateKind {
                state: start_ref.get_state_number() as usize,
                expected: "rule start",
            });
        }
        let stop_ref = atn.rule_to_stop_state[i];
        if stop_ref.state_type() != ATNStateType::RuleStop {
            return Err(CompactATNError::UnexpectedStateKind {
                state: i,
                expected: "rule stop",
            });
        }
        unsafe {
            if let Some(RuleStartState {
                ref mut stop_state, ..
            }) = start_ref.as_mut().try_as_mut()
            {
                *stop_state = stop_ref;
            }
        }
    }
    Ok(())
}

fn read_decisions(
    reader: &mut ByteReader<'_>,
    atn: &mut ATN,
    decision_count: usize,
    state_count: usize,
) -> Result<(), CompactATNError> {
    atn.decision_to_state.reserve(decision_count);
    let mut prev: i64 = 0;
    for i in 0..decision_count {
        let state_num = prev + i64::from(reader.read_svarint()?);
        let idx = check_state_index("decision state", state_num, state_count)?;
        prev = state_num;
        atn.decision_to_state.push(atn.make_state_ref(idx));
        if let Some(decision) = atn.get_state_mut(idx).get_decision_mut() {
            *decision = i as i32;
        }
    }
    Ok(())
}

fn read_modes(
    reader: &mut ByteReader<'_>,
    atn: &mut ATN,
    mode_count: usize,
    state_count: usize,
) -> Result<(), CompactATNError> {
    atn.mode_to_start_state.reserve(mode_count);
    for _ in 0..mode_count {
        let state_num = check_state_index(
            "mode start state",
            i64::from(reader.read_uvarint()?),
            state_count,
        )?;
        atn.mode_to_start_state.push(atn.make_state_ref(state_num));
    }
    Ok(())
}

fn read_lexer_actions(
    reader: &mut ByteReader<'_>,
    atn: &mut ATN,
    action_count: usize,
) -> Result<(), CompactATNError> {
    atn.lexer_actions.reserve(action_count);
    for _ in 0..action_count {
        let action_type = reader.read_u8()?;
        let action = match i32::from(action_type) {
            LEXER_ACTION_TYPE_CHANNEL => LexerAction::Channel(reader.read_svarint()?),
            LEXER_ACTION_TYPE_CUSTOM => LexerAction::Custom {
                rule_index: reader.read_svarint()?,
                action_index: reader.read_svarint()?,
            },
            LEXER_ACTION_TYPE_MODE => LexerAction::Mode(reader.read_svarint()?),
            LEXER_ACTION_TYPE_MORE => LexerAction::More,
            LEXER_ACTION_TYPE_POP_MODE => LexerAction::PopMode,
            LEXER_ACTION_TYPE_PUSH_MODE => LexerAction::PushMode(reader.read_svarint()?),
            LEXER_ACTION_TYPE_SKIP => LexerAction::Skip,
            LEXER_ACTION_TYPE_TYPE => LexerAction::Type(reader.read_svarint()?),
            _ => return Err(CompactATNError::InvalidLexerActionType { value: action_type }),
        };
        atn.lexer_actions.push(action);
    }
    Ok(())
}

fn add_rule_return_edges(atn: &mut ATN) {
    for state in atn.iter_states() {
        for tr in state.get_transitions() {
            let Some(tr) = tr.try_as::<RuleTransition>() else {
                continue;
            };
            let target = tr.get_target();
            let outermost_prec_return = if let Some(RuleStartState {
                is_left_recursive: true,
                ..
            }) =
                atn.rule_to_start_state[target.get_rule_index() as usize].try_as()
            {
                if tr.precedence() == 0 {
                    target.get_rule_index()
                } else {
                    -1
                }
            } else {
                -1
            };
            let return_tr = EpsilonTransition::create(tr.follow_state, outermost_prec_return);
            unsafe {
                atn.rule_to_stop_state[target.get_rule_index() as usize]
                    .as_mut()
                    .add_transition(return_tr);
            }
        }
    }
}

fn state_factory(kind: i32, rule_index: i32, state_number: i32, tag: u8) -> ATNState {
    let base = BaseATNState::new(state_number, rule_index, kind);
    let primary = tag & STATE_FLAG_PRIMARY != 0;
    let invalid_ref = ATNStateRef::invalid();
    match kind {
        ATNSTATE_BASIC => BasicState::create(base),
        ATNSTATE_RULE_START => RuleStartState::create(base, invalid_ref, primary),
        ATNSTATE_BLOCK_START => BasicBlockStartState::create(base, -1, primary, invalid_ref),
        ATNSTATE_PLUS_BLOCK_START => {
            PlusBlockStartState::create(base, -1, primary, invalid_ref, invalid_ref)
        }
        ATNSTATE_STAR_BLOCK_START => StarBlockStartState::create(base, -1, primary, invalid_ref),
        ATNSTATE_TOKEN_START => TokenStartState::create(base, -1, primary),
        ATNSTATE_RULE_STOP => RuleStopState::create(base),
        ATNSTATE_BLOCK_END => BlockEndState::create(base, invalid_ref),
        ATNSTATE_STAR_LOOP_BACK => StarLoopbackState::create(base),
        ATNSTATE_STAR_LOOP_ENTRY => StarLoopEntryState::create(
            base,
            -1,
            primary,
            invalid_ref,
            tag & STATE_FLAG_PRECEDENCE_DECISION != 0,
        ),
        ATNSTATE_PLUS_LOOP_BACK => PlusLoopBackState::create(base, -1, primary),
        ATNSTATE_LOOP_END => LoopEndState::create(base, invalid_ref),
        _ => unreachable!("state kind was validated"),
    }
}

fn check_index(what: &'static str, index: i64, count: usize) -> Result<usize, CompactATNError> {
    if index < 0 || index as usize >= count {
        return Err(CompactATNError::IndexOutOfBounds { what, index, count });
    }
    Ok(index as usize)
}

fn check_state_index(what: &'static str, index: i64, count: usize) -> Result<i32, CompactATNError> {
    let slot = check_index(what, index, count)?;
    Ok(slot as i32)
}

struct ByteReader<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> ByteReader<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, pos: 0 }
    }

    fn is_empty(&self) -> bool {
        self.pos >= self.bytes.len()
    }

    fn remaining(&self) -> usize {
        self.bytes.len().saturating_sub(self.pos)
    }

    fn read_u8(&mut self) -> Result<u8, CompactATNError> {
        let Some(&byte) = self.bytes.get(self.pos) else {
            return Err(CompactATNError::UnexpectedEof);
        };
        self.pos += 1;
        Ok(byte)
    }

    fn read_uvarint(&mut self) -> Result<u32, CompactATNError> {
        let mut value = 0u32;
        let mut shift = 0u32;
        loop {
            let byte = self.read_u8()?;
            if shift == 28 && byte >= 0x10 {
                return Err(CompactATNError::VarintOverflow);
            }
            value |= u32::from(byte & 0x7f) << shift;
            if byte & 0x80 == 0 {
                return Ok(value);
            }
            shift += 7;
        }
    }

    fn read_svarint(&mut self) -> Result<i32, CompactATNError> {
        let raw = self.read_uvarint()?;
        Ok(((raw >> 1) as i32) ^ -((raw & 1) as i32))
    }
}
