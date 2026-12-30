// SPDX-License-Identifier: BSD-3-Clause
// Copyright (c) 2026 Bo Lin
//! Traits and session wrappers for generated typed FFI views.

use std::error::Error;
use std::fmt;
use std::marker::PhantomData;
use std::ops::Deref;

use super::error::SyntaxDiagnostic;
use super::expected::{BindError, ExpectedGrammar};
use super::grammar::Grammar;
use super::session::ParseSession;
use super::tree::{FromRuleTree, NodeKind, Tree};

/// Error returned when a [`Tree`] cannot convert into a typed context view.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NodeConversionError {
    /// The node is a leaf rather than a rule node.
    NotARule {
        /// The actual node kind.
        actual: NodeKind,
    },
    /// The node belongs to a grammar that does not match the typed client.
    WrongGrammar(Box<BindError>),
    /// The node belongs to a different rule than expected.
    WrongRule {
        /// The expected rule index.
        expected: u32,
        /// The actual rule index.
        actual: u32,
        /// The actual rule name, when known.
        actual_name: Option<String>,
    },
    /// The node matched a different `# alt` alternative than expected.
    WrongAlternative {
        /// The rule index.
        rule_index: u32,
        /// The expected alternative index (`None` means the error fallback).
        expected_alt: Option<u16>,
        /// The actual alternative index (`None` means the error fallback).
        actual_alt: Option<u16>,
    },
}

impl fmt::Display for NodeConversionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotARule { actual } => {
                write!(f, "expected a rule node, got {actual:?}")
            }
            Self::WrongGrammar(error) => {
                write!(f, "node belongs to a different grammar: {error}")
            }
            Self::WrongRule {
                expected,
                actual,
                actual_name,
            } => match actual_name {
                Some(name) => write!(
                    f,
                    "expected rule index {expected}, got rule index {actual} ('{name}')"
                ),
                None => write!(f, "expected rule index {expected}, got rule index {actual}"),
            },
            Self::WrongAlternative {
                rule_index,
                expected_alt,
                actual_alt,
            } => write!(
                f,
                "rule {rule_index}: expected alternative {expected_alt:?}, got {actual_alt:?}"
            ),
        }
    }
}

impl Error for NodeConversionError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::WrongGrammar(error) => Some(error),
            _ => None,
        }
    }
}

/// A zero-copy typed view over a rule node in an active [`ParseSession`].
pub trait TypedNode<'s>: Copy + FromRuleTree<'s> + Deref<Target = Tree<'s>> {
    /// The zero-based rule index of this context in its grammar.
    const RULE_INDEX: u32;

    /// Returns the underlying untyped [`Tree`] view.
    fn as_tree(self) -> Tree<'s>;
}

/// Marker trait that pairs a grammar entry rule with its typed root node.
pub trait TypedRule {
    /// The typed root node view for session lifetime `'s`.
    type Node<'s>: TypedNode<'s>;

    /// The zero-based rule index passed to `antlr_parse`.
    const RULE_INDEX: u32;
}

/// An owned native parse session whose root node has typed view `R::Node<'_>`.
///
/// `Drop` frees the native session arena and any owned input buffer.
pub struct TypedParseSession<'i, R: TypedRule> {
    session: ParseSession<'i>,
    _rule: PhantomData<fn() -> R>,
}

impl<'i, R: TypedRule> TypedParseSession<'i, R> {
    /// Wraps a [`ParseSession`] whose grammar and root rule match `R`.
    ///
    /// # Safety
    ///
    /// The caller must make sure that `session.grammar()` passed
    /// [`Grammar::validate_expected`] for the client of `R` and that
    /// `session.root()` has rule index `R::RULE_INDEX`.
    #[inline]
    pub unsafe fn from_session_unchecked(session: ParseSession<'i>) -> Self {
        debug_assert_eq!(session.root().rule_index(), Some(R::RULE_INDEX));
        Self {
            session,
            _rule: PhantomData,
        }
    }

    /// Returns the typed root node of this parse tree.
    #[inline]
    pub fn root(&self) -> R::Node<'_> {
        // SAFETY: `from_session_unchecked` verified grammar and rule identity.
        unsafe { R::Node::from_rule_tree_unchecked(self.session.root()) }
    }

    /// Returns the underlying untyped [`ParseSession`].
    #[inline]
    pub fn session(&self) -> &ParseSession<'i> {
        &self.session
    }

    /// Unwraps the underlying untyped [`ParseSession`].
    #[inline]
    pub fn into_session(self) -> ParseSession<'i> {
        self.session
    }

    /// Returns the [`Grammar`] that produced this session.
    #[inline]
    pub fn grammar(&self) -> &Grammar {
        self.session.grammar()
    }

    /// Returns the UTF-8 input text that was parsed.
    #[inline]
    pub fn input(&self) -> &str {
        self.session.input()
    }

    /// Returns the syntax errors reported during the parse, in report order.
    #[inline]
    pub fn syntax_errors(&self) -> &[SyntaxDiagnostic] {
        self.session.syntax_errors()
    }

    /// Returns `true` when the parse reported at least one syntax error.
    #[inline]
    pub fn has_errors(&self) -> bool {
        self.session.has_errors()
    }
}

impl<R: TypedRule> fmt::Debug for TypedParseSession<'_, R> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TypedParseSession")
            .field("grammar", &self.grammar().name())
            .field("rule_index", &R::RULE_INDEX)
            .field("syntax_errors", &self.syntax_errors().len())
            .finish()
    }
}

/// Validates that `tree` belongs to `expected` and has rule index
/// `expected_rule`.
pub fn check_rule_tree<'s>(
    tree: Tree<'s>,
    expected_rule: u32,
    expected: &ExpectedGrammar<'_>,
) -> Result<Tree<'s>, NodeConversionError> {
    let kind = tree.kind();
    if kind != NodeKind::Rule {
        return Err(NodeConversionError::NotARule { actual: kind });
    }
    tree.validate_expected(expected)
        .map_err(|error| NodeConversionError::WrongGrammar(Box::new(error)))?;
    let actual = tree.rule_index().unwrap_or(u32::MAX);
    if actual != expected_rule {
        return Err(NodeConversionError::WrongRule {
            expected: expected_rule,
            actual,
            actual_name: tree.rule_name().map(str::to_owned),
        });
    }
    Ok(tree)
}

/// Validates that `tree` belongs to `expected`, has rule index `expected_rule`,
/// and has alternative index `expected_alt` (`None` for the error fallback).
pub fn check_alt_tree<'s>(
    tree: Tree<'s>,
    expected_rule: u32,
    expected_alt: Option<u16>,
    expected: &ExpectedGrammar<'_>,
) -> Result<Tree<'s>, NodeConversionError> {
    let tree = check_rule_tree(tree, expected_rule, expected)?;
    let actual_alt = tree.alt_label_index();
    if actual_alt != expected_alt {
        return Err(NodeConversionError::WrongAlternative {
            rule_index: expected_rule,
            expected_alt,
            actual_alt,
        });
    }
    Ok(tree)
}
