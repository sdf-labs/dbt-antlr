// SPDX-License-Identifier: BSD-3-Clause
// Copyright (c) 2026 Konstantin Vyatkin
mod analysis;
mod build;
mod compact;
#[cfg(test)]
mod general_bug_test;
#[cfg(test)]
mod interp_test;
mod interval_set;
mod lexer;
mod optimize;
mod parser;
mod runtime_build;
mod state_kind;

pub(crate) use analysis::{DecisionLookahead, left_corner_rules};
pub(crate) use build::{FinalizedAtnGraph, FinalizedTransitionKind};
pub(crate) use compact::encode_compact_atn;
pub(crate) use interval_set::IntervalSet;
pub(crate) use lexer::{CompiledLexer, compile_lexer};
pub(crate) use parser::{CompiledParser, compile_parser};
pub(crate) use state_kind::AtnStateKind;

#[cfg(test)]
pub(crate) const SERIALIZED_VERSION: i32 = 4;
