#![crate_type = "lib"]
// #![warn(missing_docs)] // warn if there is missing docs
// #![warn(missing_debug_implementations)]
// #![warn(trivial_numeric_casts)]

//! # dbt-antlr runtime library
//!
//! This is the Rust runtime for the dbt-antlr parser generator. Required by
//! parsers and lexers produced by dbt-antlr-codegen.
//!
//! This documentation refers to the API that generated parsers, lexers, and
//! syntax trees use.
//!
//! Documentation for this crate is still a work in progress, but you can find
//! some docs in the source code.
//!
//! [`CharStream`]: crate::char_stream::CharStream
//! [`TokenFactory`]: crate::token_factory::TokenFactory
//! [`Token`]: crate::token::Token
//! [`TokenStream`]: crate::token_stream::TokenStream
//! [`ParserRuleContext`]: crate::parser_rule_context::ParserRuleContext

#[doc(inline)]
pub use error_strategy::{BailErrorStrategy, DefaultErrorStrategy, ErrorStrategy};

pub use input_stream::InputStream;

#[doc(hidden)]
pub use atn::prediction_context::PredictionContextCache;
#[doc(inline)]
pub use lexer::{BaseLexer, Lexer};
#[doc(inline)]
pub use parser::{BaseParser, ListenerId, Parser};
#[doc(inline)]
pub use token_source::TokenSource;

#[doc(inline)]
pub use atn::prediction_mode::PredictionMode;

#[doc(inline)]
pub use arena::Arena;
#[cfg(feature = "arena-allocation-limit")]
#[doc(inline)]
pub use arena::{get_default_arena_alloc_limit, set_default_arena_alloc_limit};

mod arena;
mod bump_pool;

#[cfg(feature = "ffi")]
pub mod ffi;
pub mod int_stream;
#[doc(hidden)]
pub mod recognizer;
pub mod token_factory;
//pub mod tokenstream_rewriter;
pub mod char_stream;
#[doc(hidden)]
pub mod interval_set;
pub mod parser_rule_context;
mod token_source;
pub mod token_stream;
//pub mod trace_listener;
#[doc(hidden)]
pub mod dfa;
pub mod tree;
//pub mod file_stream;
pub mod atn;
pub mod common_token_stream;
pub mod error_listener;
pub mod error_strategy;
pub mod errors;
pub mod input_stream;
pub mod interpreter_rule_context;
pub mod lexer;
pub mod lexer_interpreter;
pub mod parser;
pub mod parser_interpreter;
pub mod token;
pub mod trees;
mod utils;
//pub mod tokenstream_rewriter_test;
// mod context_factory;
#[cfg(feature = "static-dfa-build")]
pub mod analysis;
pub mod prelude;
pub mod rule_context;
pub mod vocabulary;

// ======= Re-exports ========
#[cfg(feature = "stacker")]
pub use stacker;

pub const VERSION_MAJOR: &str = env!("CARGO_PKG_VERSION_MAJOR");
pub const VERSION_MINOR: &str = env!("CARGO_PKG_VERSION_MINOR");

// ======= Macros =======

pub const fn version_str_eq(a: &str, b: &str) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let (a, b) = (a.as_bytes(), b.as_bytes());
    let mut i = 0;
    while i < a.len() {
        if a[i] != b[i] {
            return false;
        }
        i += 1;
    }
    true
}
/// Parses a numeric version component (e.g. `"13"`) in const context.
///
/// Public only so [`check_version!`] can reference it from downstream crates.
#[doc(hidden)]
pub const fn version_str_to_u64(s: &str) -> u64 {
    let bytes = s.as_bytes();
    let mut n: u64 = 0;
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        assert!(b >= b'0' && b <= b'9', "version component is not numeric");
        n = n * 10 + (b - b'0') as u64;
        i += 1;
    }
    n
}

/// Compile-time compatibility gate between generated code and the runtime.
///
/// Generated parsers embed `check_version!("<major>", "<minor>")` naming the
/// runtime version the generating tool was built against. The check passes
/// when the linked runtime has the same major version and a minor version
/// greater than or equal to the generated one: additive runtime releases never
/// break previously generated code, while a runtime older than the generator
/// (or a different major) fails to compile with a clear message.
#[macro_export]
macro_rules! check_version {
    ($major:literal, $minor:literal) => {
        const _: () = assert!(
            $crate::version_str_eq($major, $crate::VERSION_MAJOR)
                && $crate::version_str_to_u64($crate::VERSION_MINOR)
                    >= $crate::version_str_to_u64($minor),
            "Generated parser is not compatible with the current runtime version: \
             it requires the same major version of dbt-antlr-runtime and at least \
             the minor version used at generation time. Update the runtime \
             dependency, or regenerate using an older dbt-antlr-codegen version."
        );
    };
}
#[macro_export]
macro_rules! impl_tree {
    // Pattern: EnumName { Variant1, Variant2, ... }
    ($enum_name:ident { $($variant:ident,)+ }) => {
        impl<'input, 'arena> Tree<'arena> for $enum_name<'input, 'arena> {
            fn get_parent(&self) -> Option<&'arena Self> {
                match self {
                    $( $enum_name::$variant(inner) => inner.get_parent(), )+
                    _ => None,
                }
            }

            fn has_parent(&self) -> bool {
                match self {
                    $( $enum_name::$variant(inner) => inner.has_parent(), )+
                    _ => false,
                }
            }

            // fn get_payload(&self) -> Box<dyn std::any::Any> {
            //     match self {
            //         $( $enum_name::$variant(inner) => Tree::get_payload(inner), )+
            //     }
            // }

            fn get_child(&self, i: usize) -> Option<&'arena Self> {
                match self {
                    $( $enum_name::$variant(inner) => inner.get_child(i), )+
                    _ => None,
                }
            }

            fn get_child_count(&self) -> usize {
                match self {
                    $( $enum_name::$variant(inner) => inner.get_child_count(), )+
                    _ => 0,
                }
            }

            fn get_children(&self) -> $crate::tree::TreeChildren<'_, 'arena, Self> {
                match self {
                    $( $enum_name::$variant(inner) => inner.get_children(), )+
                    _ => $crate::tree::TreeChildren::empty(),
                }
            }

            // fn to_string_tree(&self) -> String {
            //     match self {
            //         $( $enum_name::$variant(inner) => Tree::to_string_tree(inner), )+
            //     }
            // }
        }
    };
}

#[macro_export]
macro_rules! impl_node_kind_common {
    // Pattern: EnumName { Variant1, Variant2, ... }
    ($node_kind:ident { $($labeled_variant:ident($inner:ident),)* ; $($variant:ident),* }) => {
        #[inline(always)]
        fn set_alt_number<'input: 'arena>(
            _node: &mut TreeNode<'input, 'arena, Self, Tok>,
            _alt_number: i32,
        ) {
        }

        fn get_rule_index<'input: 'arena>(node: &TreeNode<'input, 'arena, Self, Tok>) -> usize {
            (node.node_tag() as u16)
                .checked_sub(2)
                .map_or(usize::MAX, usize::from)
        }

        #[inline(always)]
        fn get_alt_number<'input: 'arena>(_node: &TreeNode<'input, 'arena, Self, Tok>) -> i32 {
            $crate::atn::INVALID_ALT
        }

        #[inline]
        fn terminal() -> Self {
            Self::Terminal
        }

        #[inline]
        fn error() -> Self {
            Self::Error
        }

        #[inline]
        fn is_context(&self) -> bool {
            !matches!(self, Self::Terminal | Self::Error)
        }
    };
}

#[macro_export]
macro_rules! impl_node_kind {
    // No Listener and no Visitor
    //
    // The template still emits the empty visit-method slot per variant
    // (`SContext()`), so the arm accepts both spellings.
    ($enum_name:ident { $($labeled_variant:ident($inner:ident),)* ; $($variant:ident $(())?,)* }; ) => {
        impl<'arena, Tok: Token + 'arena> NodeKindType<'arena, Tok> for $enum_name {
            type Listener = dyn ParseTreeListener<'arena, Self, Tok>;

            $crate::impl_node_kind_common! { $enum_name { $($labeled_variant($inner),)* ; $($variant),* } }

            fn enter_rule<'input: 'arena>(_node: &TreeNode<'input, 'arena, Self, Tok>, _listener: &mut Self::Listener) -> Result<(), ANTLRError> {
                Ok(())
            }

            fn exit_rule<'input: 'arena>(_node: &TreeNode<'input, 'arena, Self, Tok>, _listener: &mut Self::Listener) -> Result<(), ANTLRError> {
                Ok(())
            }
        }
    };

    // Just Visitor
    ($enum_name:ident { $($labeled_variant:ident($inner:ident),)*; $($variant:ident($visit_method:ident),)* }; visitor = $visitor:ty, ) => {
        impl<'arena, Tok: Token + 'arena> NodeKindType<'arena, Tok> for $enum_name {
            type Listener = dyn ParseTreeListener<'arena, Self, Tok>;

            $crate::impl_node_kind_common! { $enum_name { $( $labeled_variant($inner),)*; $($variant),* } }

            fn enter_rule(_node: &TreeNode<'input, 'arena, Self, Tok>, _listener: &mut Self::Listener) -> Result<(), ANTLRError> {
                Ok(())
            }

            fn exit_rule(_node: &TreeNode<'input, 'arena, Self, Tok>, _listener: &mut Self::Listener) -> Result<(), ANTLRError> {
                Ok(())
            }

            // fn accept(&self, visitor: &mut Self::Visitor) -> Result<<Self::Visitor as ParseTreeVisitor<'input, 'arena, Self>>::Return, ANTLRError>
            // {
            //     match self {
            //         $( $enum_name::$labeled_variant(inner) => inner.dispatch_visit(visitor), )*
            //         $( $enum_name::$variant(inner) => visitor.$visit_method(inner), )*
            //         $enum_name::Terminal(inner) => { visitor.visit_terminal(inner) },
            //         $enum_name::Error(inner) => { visitor.visit_error_node(inner) },
            //     }
            // }
        }
    };

    // Just Listener
    ($enum_name:ident { $($labeled_variant:ident($inner:ident),)*; $($variant:ident($enter_method:ident, $exit_method:ident, ),)* }; listener = $listener:ty, ) => {
        impl<'arena, Tok: Token + 'arena> NodeKindType<'arena, Tok> for $enum_name {
            type Listener = $listener;

            $crate::impl_node_kind_common! { $enum_name { $( $labeled_variant($inner),)*; $($variant),* } }

            fn enter_rule<'input: 'arena>(node: &TreeNode<'input, 'arena, Self, Tok>, listener: &mut Self::Listener) -> Result<(), ANTLRError> {
                match node.node_tag() {
                    $( $enum_name::$labeled_variant => $crate::cast_unchecked!(node => $inner<'input, 'arena, Tok>).dispatch_enter(listener), )*
                    $( $enum_name::$variant => listener.$enter_method($crate::cast_unchecked!(node.ctx_ptr() => $variant<'input, 'arena, Tok>)), )*
                    $enum_name::Terminal => { listener.visit_terminal($crate::cast_unchecked!(node.ctx_ptr() => TerminalNode<'input, 'arena, Tok>)) },
                    $enum_name::Error => { listener.visit_error_node($crate::cast_unchecked!(node.ctx_ptr() => ErrorNode<'input, 'arena, Tok>)) },
                }
            }

            fn exit_rule<'input: 'arena>(node: &TreeNode<'input, 'arena, Self, Tok>, listener: &mut Self::Listener) -> Result<(), ANTLRError> {
                match node.node_tag() {
                    $( $enum_name::$labeled_variant => $crate::cast_unchecked!(node => $inner<'input, 'arena, Tok>).dispatch_exit(listener), )*
                    $( $enum_name::$variant => listener.$exit_method($crate::cast_unchecked!(node.ctx_ptr() => $variant<'input, 'arena, Tok>)), )*
                    $enum_name::Terminal => { listener.visit_terminal($crate::cast_unchecked!(node.ctx_ptr() => TerminalNode<'input, 'arena, Tok>)) },
                    $enum_name::Error => { listener.visit_error_node($crate::cast_unchecked!(node.ctx_ptr() => ErrorNode<'input, 'arena, Tok>)) },
                }
            }
        }
    };

    // Both listener and visitor
    ($enum_name:ident { $($labeled_variant:ident($inner:ident),)*; $($variant:ident($enter_method:ident, $exit_method:ident, $visit_method:ident),)* }; listener = $listener:ty, visitor = $visitor:ident, ) => {
        impl<'arena, Tok: Token + 'arena> NodeKindType<'arena, Tok> for $enum_name {
            type Listener = $listener;

            $crate::impl_node_kind_common! { $enum_name { $($labeled_variant($inner),)*; $($variant),* } }

            fn enter_rule<'input: 'arena>(node: &TreeNode<'input, 'arena, Self, Tok>, listener: &mut Self::Listener) -> Result<(), ANTLRError> {
                match node.node_tag() {
                    $( $enum_name::$labeled_variant => $crate::cast_unchecked!(node => $inner<'input, 'arena, Tok>).dispatch_enter(listener), )*
                    $( $enum_name::$variant => listener.$enter_method($crate::cast_unchecked!(node.ctx_ptr() => $variant<'input, 'arena, Tok>)), )*
                    $enum_name::Terminal => { listener.visit_terminal($crate::cast_unchecked!(node.ctx_ptr() => TerminalNode<'input, 'arena, Tok>)) },
                    $enum_name::Error => { listener.visit_error_node($crate::cast_unchecked!(node.ctx_ptr() => ErrorNode<'input, 'arena, Tok>)) },
                }
            }

            fn exit_rule<'input: 'arena>(node: &TreeNode<'input, 'arena, Self, Tok>, listener: &mut Self::Listener) -> Result<(), ANTLRError> {
                match node.node_tag() {
                    $( $enum_name::$labeled_variant => $crate::cast_unchecked!(node => $inner<'input, 'arena, Tok>).dispatch_exit(listener), )*
                    $( $enum_name::$variant => listener.$exit_method($crate::cast_unchecked!(node.ctx_ptr() => $variant<'input, 'arena, Tok>)), )*
                    $enum_name::Terminal => { listener.visit_terminal($crate::cast_unchecked!(node.ctx_ptr() => TerminalNode<'input, 'arena, Tok>)) },
                    $enum_name::Error => { listener.visit_error_node($crate::cast_unchecked!(node.ctx_ptr() => ErrorNode<'input, 'arena, Tok>)) },
                }
            }
        }

        impl<'input, 'arena, Tok: Token + 'arena> Visitable<'input, 'arena, Tok> for TreeNode<'input, 'arena, $enum_name, Tok>
        where
            'input: 'arena,
        {
            fn accept<V>(&'arena self, visitor: &mut V) -> Result<V::Return, ANTLRError>
            where
                V: $visitor<'input, 'arena, Tok> + ?Sized,
            {
                match self.node_tag() {
                    $( $enum_name::$labeled_variant => $crate::cast_unchecked!(self => $inner<'input, 'arena, Tok>).accept(visitor), )*
                    $( $enum_name::$variant => visitor.$visit_method($crate::cast_unchecked!(self.ctx_ptr() => $variant<'input, 'arena, Tok>)), )+
                    $enum_name::Terminal => { visitor.visit_terminal($crate::cast_unchecked!(self.ctx_ptr() => TerminalNode<'input, 'arena, Tok>)) },
                    $enum_name::Error => { visitor.visit_error_node($crate::cast_unchecked!(self.ctx_ptr() => ErrorNode<'input, 'arena, Tok>)) },
                }
            }
        }
    };
}

#[macro_export]
macro_rules! impl_listener_dispatch {
    // Pattern: EnumName { Variant1, Variant2, ... }
    ($listener:ident::$node_name:ident::$enum_name:ident { $($variant:ident($enter_method:ident, $exit_method:ident),)+ }) => {
        impl<'input, 'arena, Tok: Token + 'input> $enum_name<'input, 'arena, Tok>
        where
            'input: 'arena,
        {
            fn dispatch_enter(&self, listener: &mut (dyn $listener<'arena, Tok> + 'static)) -> Result<(), ANTLRError>
            {
                match self {
                    $( $enum_name::$variant(inner) => listener.$enter_method(inner), )+
                    $enum_name::Error(_) => Ok(()),
                }
            }

            fn dispatch_exit(&self, listener: &mut (dyn $listener<'arena, Tok> + 'static)) -> Result<(), ANTLRError>
            {
                match self {
                    $( $enum_name::$variant(inner) => listener.$exit_method(inner), )+
                    $enum_name::Error(_) => Ok(()),
                }
            }
        }
    };
}

#[macro_export]
macro_rules! impl_visitable {
    // Pattern: EnumName { Variant1, Variant2, ... }
    ($visitor:ident::$enum_name:ident { $($variant:ident($visit_method:ident),)+ }) => {
        impl<'input, 'arena, Tok: Token + 'input> Visitable<'input, 'arena, Tok> for $enum_name<'input, 'arena, Tok> {
            fn accept<V>(&'arena self, visitor: &mut V) -> Result<V::Return, ANTLRError>
            where
                V: $visitor<'input, 'arena, Tok> + ?Sized,
            {
                match self {
                    $( $enum_name::$variant(inner) => visitor.$visit_method(inner), )+
                    $enum_name::Error(_) => Ok(Default::default()),
                }
            }
        }
    };
    ($visitor:ident::$ctx_name:ident($visit_method:ident)) => {
        impl<'input, 'arena, Tok: Token + 'input> Visitable<'input, 'arena, Tok> for $ctx_name<'input, 'arena, Tok> {
            fn accept<V>(&'arena self, visitor: &mut V) -> Result<V::Return, ANTLRError>
            where
                V: $visitor<'input, 'arena, Tok> + ?Sized,
            {
                visitor.$visit_method(self)
            }
        }
    };
}

#[macro_export]
macro_rules! impl_rule_context {
    // Pattern: EnumName { Variant1, Variant2, ... }
    ($enum_name:ident { $($ref_variant:ident,)* } $({ $($inline_variant:ident,)+ })?) => {
        impl<'input, 'arena, Tok> RuleContext<'arena> for $enum_name<'input, 'arena, Tok>
        where
            'input: 'arena,
            Tok: Token + 'input,
        {
            fn get_rule_index(&self) -> usize {
                match self {
                    // Generate a match arm for every variant
                    $( $enum_name::$ref_variant(inner) => RuleContext::get_rule_index(&**inner), )*
                    $($( $enum_name::$inline_variant(inner) => RuleContext::get_rule_index(inner), )+)?
                }
            }

            #[inline(always)]
            fn get_alt_number(&self) -> i32 {
                $crate::atn::INVALID_ALT
            }

            fn get_invoking_state(&self) -> i32 {
                match self {
                    $( $enum_name::$ref_variant(inner) => RuleContext::get_invoking_state(&**inner), )*
                    $($( $enum_name::$inline_variant(inner) => RuleContext::get_invoking_state(inner), )+)?
                }
            }

            fn get_parent_ctx(&self) -> Option<&'arena dyn RuleContext<'arena>> {
                match self {
                    $( $enum_name::$ref_variant(inner) => RuleContext::get_parent_ctx(&**inner), )*
                    $($( $enum_name::$inline_variant(inner) => RuleContext::get_parent_ctx(inner), )+)?
                }
            }

            fn get_node_text(&self, rule_names: &[&str]) -> String {
                match self {
                    $( $enum_name::$ref_variant(inner) => RuleContext::get_node_text(&**inner, rule_names), )*
                    $($( $enum_name::$inline_variant(inner) => RuleContext::get_node_text(inner, rule_names), )+)?
                }
            }

        }
    };
}

#[macro_export]
macro_rules! impl_parser_rule_context {
    // Pattern: EnumName { Variant1, Variant2, ... }
    ($enum_name:ident { $($ref_variant:ident,)* } $({ $($inline_variant:ident,)+ })?) => {
        impl<'input, 'arena, Tok> ParserRuleContext<'input, 'arena> for $enum_name<'input, 'arena, Tok>
        where
            'input: 'arena,
            Tok: Token + 'input,
        {
            fn start(&self) -> &'arena dyn $crate::token::Token {
                match self {
                    $( $enum_name::$ref_variant(inner) => ParserRuleContext::start(&**inner), )*
                    $($( $enum_name::$inline_variant(inner) => ParserRuleContext::start(inner), )+)?
                }
            }

            fn stop(&self) -> &'arena dyn $crate::token::Token {
                match self {
                    $( $enum_name::$ref_variant(inner) => ParserRuleContext::stop(&**inner), )*
                    $($( $enum_name::$inline_variant(inner) => ParserRuleContext::stop(inner), )+)?
                }
            }

            fn get_parent_ctx(&self) -> Option<&'arena dyn ParserRuleContext<'input, 'arena>> {
                match self {
                    $( $enum_name::$ref_variant(inner) => ParserRuleContext::get_parent_ctx(&**inner), )*
                    $($( $enum_name::$inline_variant(inner) => ParserRuleContext::get_parent_ctx(inner), )+)?
                }
            }

            fn get_child_ctx(&self, _i: usize) -> Option<&'arena dyn ParserRuleContext<'input, 'arena>> {
                match self {
                    $( $enum_name::$ref_variant(inner) => ParserRuleContext::get_child_ctx(&**inner, _i), )*
                    $($( $enum_name::$inline_variant(inner) => ParserRuleContext::get_child_ctx(inner, _i), )+)?
                }
            }

            fn get_child_count(&self) -> usize {
                match self {
                    $( $enum_name::$ref_variant(inner) => ParserRuleContext::get_child_count(&**inner), )*
                    $($( $enum_name::$inline_variant(inner) => ParserRuleContext::get_child_count(inner), )+)?
                }
            }

            fn iter_children<'a>(
                &'a self,
            ) -> $crate::parser_rule_context::ChildrenIter<'a, 'input, 'arena>
            where
                'input: 'a,
                'arena: 'a,
            {
                match self {
                    $( $enum_name::$ref_variant(inner) => ParserRuleContext::iter_children(&**inner), )*
                    $($( $enum_name::$inline_variant(inner) => ParserRuleContext::iter_children(inner), )+)?
                }
            }

            fn get_token(&self, _ttype: i32, _pos: usize) -> Option<&'arena dyn $crate::token::Token> {
                match self {
                    $( $enum_name::$ref_variant(inner) => ParserRuleContext::get_token(&**inner, _ttype, _pos), )*
                    $($( $enum_name::$inline_variant(inner) => ParserRuleContext::get_token(inner, _ttype, _pos), )+)?
                }
            }

            fn get_tokens<'a>(
                &'a self,
                _ttype: i32,
            ) -> $crate::parser_rule_context::TokensIter<'a, 'input, 'arena>
            where
                'input: 'a,
                'arena: 'a,
            {
                match self {
                    $( $enum_name::$ref_variant(inner) => ParserRuleContext::get_tokens(&**inner, _ttype), )*
                    $($( $enum_name::$inline_variant(inner) => ParserRuleContext::get_tokens(inner, _ttype), )+)?
                }
            }

            fn get_text(&self) -> String {
                match self {
                    $( $enum_name::$ref_variant(inner) => ParserRuleContext::get_text(&**inner), )*
                    $($( $enum_name::$inline_variant(inner) => ParserRuleContext::get_text(inner), )+)?
                }
            }
       }
    };
}

#[macro_export]
macro_rules! impl_tree_trait_delegates {
    ($node_kind:ident::$enum_name:ident { $($variant:ident),+ $(,)? }) => {};
}

#[macro_export]
macro_rules! impl_node_inner {
    ($node_kind:ident::$node_variant:ident::$context_all:ident { $($variant:ident),+ $(,)? }) => {
        impl<'input, 'arena, Tok> NodeInner<'input, 'arena, $node_kind, Tok>
            for $context_all<'input, 'arena, Tok>
        where
            'input: 'arena,
            Tok: Token + 'input,
        {
            fn cast_from<'a>(node: &'a TreeNode<'input, 'arena, $node_kind, Tok>) -> Option<&'a Self> {
                match node.node_tag() {
                    $node_kind::$node_variant => Some($crate::cast_unchecked!(node => Self)),
                    _ => None,
                }
            }

            #[inline(always)]
            unsafe fn cast_from_unchecked<'a>(
                node: &'a TreeNode<'input, 'arena, $node_kind, Tok>,
            ) -> &'a Self {
                debug_assert_eq!(node.node_tag(), $node_kind::$node_variant);
                $crate::cast_unchecked!(node => Self)
            }

            fn cast_from_mut<'a>(node: &'a mut TreeNode<'input, 'arena, $node_kind, Tok>) -> Option<&'a mut Self>
            where
                Self: Sized,
            {
                match node.node_tag() {
                    $node_kind::$node_variant => Some($crate::cast_unchecked!(node => mut Self)),
                    _ => None,
                }
            }

            fn as_node(&self) -> &TreeNode<'input, 'arena, $node_kind, Tok> {
                $crate::cast_unchecked!(self => TreeNode<'input, 'arena, $node_kind, Tok>)
            }

            fn as_node_mut(&mut self) -> &mut TreeNode<'input, 'arena, $node_kind, Tok> {
                $crate::cast_unchecked!(self => mut TreeNode<'input, 'arena, $node_kind, Tok>)
            }

            fn iter_child_nodes(&self) -> $crate::tree::TreeChildren<'_, 'arena, TreeNode<'input, 'arena, $node_kind, Tok>> {
                match self {
                    $( $context_all::$variant(inner) => inner.get_children(), )+
                }
            }
        }
    };
}

#[macro_export]
macro_rules! impl_token_source {
    ($lexer:ident) => {
        impl<'input, 'arena, Input, TF> $crate::TokenSource<'input, 'arena, TF>
            for $lexer<'input, 'arena, Input, TF>
        where
            TF: $crate::token_factory::TokenFactory<'input, 'arena> + 'arena,
            Input: $crate::char_stream::CharStream<'input>,
        {
            #[inline]
            fn next_token(&mut self) -> &'arena mut TF::Tok {
                self.base.next_token()
            }

            #[inline]
            fn get_line(&self) -> u32 {
                self.base.get_line()
            }

            #[inline]
            fn get_char_position_in_line(&self) -> i32 {
                self.base.get_char_position_in_line()
            }

            #[inline]
            fn get_input_stream(&mut self) -> Option<&mut dyn $crate::int_stream::IntStream> {
                self.base.get_input_stream()
            }

            #[inline]
            fn get_source_name(&self) -> String {
                self.base.get_source_name()
            }

            #[inline]
            fn get_token_factory(&self) -> &TF {
                self.base.get_token_factory()
            }

            #[inline]
            fn get_dfa_string(&self) -> String {
                self.base.get_dfa_string()
            }
        }
    };
}

#[macro_export]
macro_rules! impl_deref {
    (parser => $parser_name:ident) => {
        impl<'input, 'arena, Input, TF> Deref for $parser_name<'input, 'arena, Input, TF>
        where
            'input: 'arena,
            TF: TokenFactory<'input, 'arena> + 'arena,
            Input: TokenStream<'input, 'arena, TF> + 'arena,
        {
            type Target = BaseParserType<'input, 'arena, Input, TF>;
            fn deref(&self) -> &Self::Target {
                &self.base
            }
        }

        impl<'input, 'arena, Input, TF> DerefMut for $parser_name<'input, 'arena, Input, TF>
        where
            'input: 'arena,
            TF: TokenFactory<'input, 'arena> + 'arena,
            Input: TokenStream<'input, 'arena, TF> + 'arena,
        {
            fn deref_mut(&mut self) -> &mut Self::Target {
                &mut self.base
            }
        }
    };
    (lexer => $lexer_name:ident) => {
        impl<'input, 'arena, Input, TF> Deref for $lexer_name<'input, 'arena, Input, TF>
        where
            'input: 'arena,
            TF: TokenFactory<'input, 'arena> + 'arena,
            Input: CharStream<'input> + 'arena,
        {
            type Target = BaseLexerType<'input, 'arena, Input, TF>;
            fn deref(&self) -> &Self::Target {
                &self.base
            }
        }

        impl<'input, 'arena, Input, TF> DerefMut for $lexer_name<'input, 'arena, Input, TF>
        where
            'input: 'arena,
            TF: TokenFactory<'input, 'arena> + 'arena,
            Input: CharStream<'input> + 'arena,
        {
            fn deref_mut(&mut self) -> &mut Self::Target {
                &mut self.base
            }
        }
    };
}

pub const STACKER_RED_ZONE_BYTES: usize = 64 * 1024;
pub const STACKER_GROWTH_BYTES: usize = 1024 * 1024;

#[cfg(all(feature = "stacker", not(target_family = "wasm")))]
#[cold]
#[inline(never)]
fn grow_rule_stack(
    f: &mut dyn FnMut() -> Result<(), errors::ANTLRError>,
) -> Result<(), errors::ANTLRError> {
    stacker::grow(STACKER_GROWTH_BYTES, f)
}

#[cfg(all(feature = "stacker", not(target_family = "wasm")))]
#[inline]
#[doc(hidden)]
pub fn run_rule_body<F: FnOnce() -> Result<(), errors::ANTLRError>>(
    f: F,
) -> Result<(), errors::ANTLRError> {
    if stacker::remaining_stack().is_some_and(|rem| rem >= STACKER_RED_ZONE_BYTES) {
        f()
    } else {
        let mut f = Some(f);
        grow_rule_stack(&mut || f.take().unwrap()())
    }
}

#[cfg(not(all(feature = "stacker", not(target_family = "wasm"))))]
#[inline(always)]
#[doc(hidden)]
pub fn run_rule_body<F: FnOnce() -> Result<(), errors::ANTLRError>>(
    f: F,
) -> Result<(), errors::ANTLRError> {
    f()
}

#[cfg(all(feature = "stacker", not(target_family = "wasm")))]
#[macro_export]
macro_rules! maybe_grow_stack {
    ($body:block) => {
        $crate::stacker::maybe_grow(
            $crate::STACKER_RED_ZONE_BYTES,
            $crate::STACKER_GROWTH_BYTES,
            || $body,
        )
    };
}
#[cfg(not(all(feature = "stacker", not(target_family = "wasm"))))]
#[macro_export]
macro_rules! maybe_grow_stack {
    ($body:block) => {
        $body
    };
}

#[macro_export]
macro_rules! cast_unchecked {
    ($ptr:expr => $target:ty) => {{
        let ptr = ($ptr as *const _ as *const ()).cast::<$target>();
        unsafe { &*ptr }
    }};
    ($ptr:expr => mut $target:ty) => {{
        let ptr = ($ptr as *mut _ as *mut ()).cast::<$target>();
        unsafe { &mut *ptr }
    }};
}

#[macro_export]
macro_rules! impl_ctx {
    ($nodekind:ident, $ctx:ident, $ext:ident, $rule:expr) => {
        pub type $ctx<'input, 'arena, Tok = $crate::token::CommonToken<'input>> =
            $crate::parser_rule_context::BaseParserRuleContext<
                'input,
                'arena,
                $ext<'input, 'arena, Tok>,
                $nodekind,
                Tok,
            >;

        #[derive(Debug)]
        pub struct $ext<'input: 'arena, 'arena, Tok: $crate::token::Token + 'input = $crate::token::CommonToken<'input>> {
            ph: ::std::marker::PhantomData<(&'arena (), &'input Tok)>,
        }

        impl<'input: 'arena, 'arena, Tok: $crate::token::Token + 'input> $ext<'input, 'arena, Tok> {
            fn create(
                arena: &'arena $crate::Arena,
                parent: ::std::option::Option<
                    &'arena $crate::tree::TreeNode<'input, 'arena, $nodekind, Tok>,
                >,
                invoking_state: i32,
            ) -> ::std::result::Result<
                &'arena mut $crate::tree::TreeNode<'input, 'arena, $nodekind, Tok>,
                $crate::errors::ANTLRError,
            > {
                $crate::parser_rule_context::BaseParserRuleContext::create(
                    arena,
                    parent,
                    invoking_state,
                    $ext {
                        ph: ::std::marker::PhantomData,
                    },
                )
            }
        }

        $crate::impl_ctx!(@plain $nodekind::$ctx, $ext, $rule);
    };

    (@plain $nodekind:ident::$variant:ident, $ext:ident, $rule:expr) => {
        impl<'input: 'arena, 'arena, Tok> $crate::rule_context::CustomRuleContext<'input, 'arena, Tok>
            for $ext<'input, 'arena, Tok>
        where
            Tok: $crate::token::Token + 'input,
        {
            type NodeKind = $nodekind;

            fn node_tag() -> $nodekind {
                $nodekind::$variant
            }

            fn get_rule_index(&self) -> usize {
                $rule
            }

            #[inline]
            fn make_node(
                arena: &'arena $crate::Arena,
                ctx: $crate::parser_rule_context::BaseParserRuleContext<
                    'input,
                    'arena,
                    Self,
                    Self::NodeKind,
                    Tok,
                >,
            ) -> *mut $crate::tree::TreeNode<'input, 'arena, Self::NodeKind, Tok> {
                arena.alloc_zeroed_node(ctx)
            }

            fn cast_from<'a>(
                node: &'a $crate::tree::TreeNode<'input, 'arena, Self::NodeKind, Tok>,
            ) -> ::std::option::Option<
                &'a $crate::parser_rule_context::BaseParserRuleContext<
                    'input,
                    'arena,
                    Self,
                    Self::NodeKind,
                    Tok,
                >,
            > {
                if node.node_tag()
                    == <Self as $crate::rule_context::CustomRuleContext<'input, 'arena, Tok>>::node_tag()
                {
                    ::std::option::Option::Some($crate::cast_unchecked!(node.ctx_ptr() => $crate::parser_rule_context::BaseParserRuleContext<'input, 'arena, Self, Self::NodeKind, Tok>))
                } else {
                    ::std::option::Option::None
                }
            }

            #[inline(always)]
            unsafe fn cast_from_unchecked<'a>(
                node: &'a $crate::tree::TreeNode<'input, 'arena, Self::NodeKind, Tok>,
            ) -> &'a $crate::parser_rule_context::BaseParserRuleContext<
                'input,
                'arena,
                Self,
                Self::NodeKind,
                Tok,
            > {
                debug_assert_eq!(
                    node.node_tag(),
                    <Self as $crate::rule_context::CustomRuleContext<'input, 'arena, Tok>>::node_tag()
                );
                $crate::cast_unchecked!(node.ctx_ptr() => $crate::parser_rule_context::BaseParserRuleContext<'input, 'arena, Self, Self::NodeKind, Tok>)
            }

            fn cast_from_mut<'a>(
                node: &'a mut $crate::tree::TreeNode<'input, 'arena, Self::NodeKind, Tok>,
            ) -> ::std::option::Option<
                &'a mut $crate::parser_rule_context::BaseParserRuleContext<
                    'input,
                    'arena,
                    Self,
                    Self::NodeKind,
                    Tok,
                >,
            > {
                if node.node_tag()
                    == <Self as $crate::rule_context::CustomRuleContext<'input, 'arena, Tok>>::node_tag()
                {
                    ::std::option::Option::Some($crate::cast_unchecked!(node.ctx_ptr() => mut $crate::parser_rule_context::BaseParserRuleContext<'input, 'arena, Self, Self::NodeKind, Tok>))
                } else {
                    ::std::option::Option::None
                }
            }
        }
    };

    (@labeled $nodekind:ident::$variant:ident, $ctxall:ident, $ext:ident, $rule:expr) => {
        impl<'input: 'arena, 'arena, Tok> $crate::rule_context::CustomRuleContext<'input, 'arena, Tok>
            for $ext<'input, 'arena, Tok>
        where
            Tok: $crate::token::Token + 'input,
        {
            type NodeKind = $nodekind;

            fn node_tag() -> $nodekind {
                $nodekind::$variant
            }

            fn get_rule_index(&self) -> usize {
                $rule
            }

            #[inline]
            fn make_node(
                arena: &'arena $crate::Arena,
                ctx: $crate::parser_rule_context::BaseParserRuleContext<
                    'input,
                    'arena,
                    Self,
                    Self::NodeKind,
                    Tok,
                >,
            ) -> *mut $crate::tree::TreeNode<'input, 'arena, Self::NodeKind, Tok> {
                arena.alloc_labeled_node($ctxall::Error(ctx))
            }

            fn cast_from<'a>(
                node: &'a $crate::tree::TreeNode<'input, 'arena, Self::NodeKind, Tok>,
            ) -> ::std::option::Option<
                &'a $crate::parser_rule_context::BaseParserRuleContext<
                    'input,
                    'arena,
                    Self,
                    Self::NodeKind,
                    Tok,
                >,
            > {
                if node.node_tag()
                    == <Self as $crate::rule_context::CustomRuleContext<'input, 'arena, Tok>>::node_tag()
                {
                    ::std::option::Option::Some($crate::cast_unchecked!(node.ctx_ptr() => $crate::parser_rule_context::BaseParserRuleContext<'input, 'arena, Self, Self::NodeKind, Tok>))
                } else {
                    ::std::option::Option::None
                }
            }

            #[inline(always)]
            unsafe fn cast_from_unchecked<'a>(
                node: &'a $crate::tree::TreeNode<'input, 'arena, Self::NodeKind, Tok>,
            ) -> &'a $crate::parser_rule_context::BaseParserRuleContext<
                'input,
                'arena,
                Self,
                Self::NodeKind,
                Tok,
            > {
                debug_assert_eq!(
                    node.node_tag(),
                    <Self as $crate::rule_context::CustomRuleContext<'input, 'arena, Tok>>::node_tag()
                );
                $crate::cast_unchecked!(node.ctx_ptr() => $crate::parser_rule_context::BaseParserRuleContext<'input, 'arena, Self, Self::NodeKind, Tok>)
            }

            fn cast_from_mut<'a>(
                node: &'a mut $crate::tree::TreeNode<'input, 'arena, Self::NodeKind, Tok>,
            ) -> ::std::option::Option<
                &'a mut $crate::parser_rule_context::BaseParserRuleContext<
                    'input,
                    'arena,
                    Self,
                    Self::NodeKind,
                    Tok,
                >,
            > {
                if node.node_tag()
                    == <Self as $crate::rule_context::CustomRuleContext<'input, 'arena, Tok>>::node_tag()
                {
                    ::std::option::Option::Some($crate::cast_unchecked!(node.ctx_ptr() => mut $crate::parser_rule_context::BaseParserRuleContext<'input, 'arena, Self, Self::NodeKind, Tok>))
                } else {
                    ::std::option::Option::None
                }
            }
        }
    };

    (@alt $nodekind:ident::$base:ident, $ctxall:ident::$variant:ident, $ext:ident, $rule:expr) => {
        impl<'input: 'arena, 'arena, Tok> $crate::rule_context::CustomRuleContext<'input, 'arena, Tok>
            for $ext<'input, 'arena, Tok>
        where
            Tok: $crate::token::Token + 'input,
        {
            type NodeKind = $nodekind;

            fn node_tag() -> $nodekind {
                $nodekind::$base
            }

            fn get_rule_index(&self) -> usize {
                $rule
            }

            #[inline]
            fn make_node(
                arena: &'arena $crate::Arena,
                ctx: $crate::parser_rule_context::BaseParserRuleContext<
                    'input,
                    'arena,
                    Self,
                    Self::NodeKind,
                    Tok,
                >,
            ) -> *mut $crate::tree::TreeNode<'input, 'arena, Self::NodeKind, Tok> {
                arena.alloc_labeled_node($ctxall::$variant(ctx))
            }

            fn cast_from<'a>(
                node: &'a $crate::tree::TreeNode<'input, 'arena, Self::NodeKind, Tok>,
            ) -> ::std::option::Option<
                &'a $crate::parser_rule_context::BaseParserRuleContext<
                    'input,
                    'arena,
                    Self,
                    Self::NodeKind,
                    Tok,
                >,
            > {
                if node.node_tag()
                    == <Self as $crate::rule_context::CustomRuleContext<'input, 'arena, Tok>>::node_tag()
                {
                    match $crate::cast_unchecked!(node => $ctxall<'input, 'arena, Tok>) {
                        $ctxall::$variant(ctx) => ::std::option::Option::Some(ctx),
                        _ => ::std::option::Option::None,
                    }
                } else {
                    ::std::option::Option::None
                }
            }

            #[inline(always)]
            unsafe fn cast_from_unchecked<'a>(
                node: &'a $crate::tree::TreeNode<'input, 'arena, Self::NodeKind, Tok>,
            ) -> &'a $crate::parser_rule_context::BaseParserRuleContext<
                'input,
                'arena,
                Self,
                Self::NodeKind,
                Tok,
            > {
                debug_assert_eq!(
                    node.node_tag(),
                    <Self as $crate::rule_context::CustomRuleContext<'input, 'arena, Tok>>::node_tag()
                );
                match $crate::cast_unchecked!(node => $ctxall<'input, 'arena, Tok>) {
                    $ctxall::$variant(ctx) => ctx,
                    _ => {
                        debug_assert!(false, "mismatched labeled alternative variant");
                        ::std::hint::unreachable_unchecked()
                    }
                }
            }

            fn cast_from_mut<'a>(
                node: &'a mut $crate::tree::TreeNode<'input, 'arena, Self::NodeKind, Tok>,
            ) -> ::std::option::Option<
                &'a mut $crate::parser_rule_context::BaseParserRuleContext<
                    'input,
                    'arena,
                    Self,
                    Self::NodeKind,
                    Tok,
                >,
            > {
                if node.node_tag()
                    == <Self as $crate::rule_context::CustomRuleContext<'input, 'arena, Tok>>::node_tag()
                {
                    match $crate::cast_unchecked!(node => mut $ctxall<'input, 'arena, Tok>) {
                        $ctxall::$variant(ctx) => ::std::option::Option::Some(ctx),
                        _ => ::std::option::Option::None,
                    }
                } else {
                    ::std::option::Option::None
                }
            }
        }
    };
}

#[macro_export]
macro_rules! parse_rule {
    (@body guarded $body:block) => {
        $crate::run_rule_body(|| {
            $body
            ::std::result::Result::Ok(())
        })
    };
    (@body unguarded $body:block) => {{
        #[allow(clippy::redundant_closure_call)]
        (|| {
            $body
            ::std::result::Result::Ok(())
        })()
    }};

    (@emit $mode:ident; catch rec $recog:ident = $self:expr, $parentctx:ident, $parentstate:ident, $ctx:ty, $rule:expr, $state:expr, $create:expr; $prec:ident; $body:block; [$($exceptions:tt)*]; [$($finally:tt)*]) => {
        {
            let $recog = $self;
            let $parentctx = $recog.base.ctx();
            let $parentstate = $recog.base.get_state();
            $recog
                .base
                .enter_recursion_rule(($create)($parentctx)?, $state, $rule, $prec)?;
            let result: ::std::result::Result<(), $crate::errors::ANTLRError> =
                $crate::parse_rule!(@body $mode $body);
            match result {
                ::std::result::Result::Ok(_) => {}
                $($exceptions)*
                ::std::result::Result::Err(e) => {
                    $recog.err_handler.handle_rule_error(&mut $recog.base, e)?;
                }
            }
            $($finally)*
            $recog
                .base
                .unroll_recursion_context($parentctx)
                .map(|ctx| unsafe { ctx.as_rule_context_unchecked() })
        }
    };

    (@emit $mode:ident; catch $recog:ident = $self:expr, $parentctx:ident, $ctx:ty, $rule:expr, $state:expr, $create:expr; $body:block; [$($exceptions:tt)*]; [$($finally:tt)*]) => {
        {
            let $recog = $self;
            let $parentctx = $recog.base.ctx();
            $recog.base.enter_rule(($create)($parentctx)?, $state, $rule)?;
            let result: ::std::result::Result<(), $crate::errors::ANTLRError> =
                $crate::parse_rule!(@body $mode $body);
            match result {
                ::std::result::Result::Ok(_) => {}
                $($exceptions)*
                ::std::result::Result::Err(e) => {
                    $recog.err_handler.handle_rule_error(&mut $recog.base, e)?;
                }
            }
            $($finally)*
            $recog
                .base
                .exit_rule()
                .map(|ctx| unsafe { ctx.as_rule_context_unchecked() })
        }
    };

    (@emit $mode:ident; rec $recog:ident = $self:expr, $parentctx:ident, $parentstate:ident, $ctx:ty, $rule:expr, $state:expr, $create:expr; $prec:ident; $body:block) => {
        {
            let $recog = $self;
            let $parentctx = $recog.base.ctx();
            let $parentstate = $recog.base.get_state();
            $recog
                .base
                .enter_recursion_rule(($create)($parentctx)?, $state, $rule, $prec)?;
            let result: ::std::result::Result<(), $crate::errors::ANTLRError> =
                $crate::parse_rule!(@body $mode $body);
            if let ::std::result::Result::Err(e) = result {
                $recog.err_handler.handle_rule_error(&mut $recog.base, e)?;
            }
            $recog
                .base
                .unroll_recursion_context($parentctx)
                .map(|ctx| unsafe { ctx.as_rule_context_unchecked() })
        }
    };

    (@emit $mode:ident; $recog:ident = $self:expr, $parentctx:ident, $ctx:ty, $rule:expr, $state:expr, $create:expr; $body:block) => {
        {
            let $recog = $self;
            let $parentctx = $recog.base.ctx();
            $recog.base.enter_rule(($create)($parentctx)?, $state, $rule)?;
            let result: ::std::result::Result<(), $crate::errors::ANTLRError> =
                $crate::parse_rule!(@body $mode $body);
            if let ::std::result::Result::Err(e) = result {
                $recog.err_handler.handle_rule_error(&mut $recog.base, e)?;
            }
            $recog
                .base
                .exit_rule()
                .map(|ctx| unsafe { ctx.as_rule_context_unchecked() })
        }
    };

    (unguarded catch rec $recog:ident = $($tt:tt)*) => {
        $crate::parse_rule!(@emit unguarded; catch rec $recog = $($tt)*)
    };
    (unguarded catch $recog:ident = $($tt:tt)*) => {
        $crate::parse_rule!(@emit unguarded; catch $recog = $($tt)*)
    };
    (unguarded rec $recog:ident = $($tt:tt)*) => {
        $crate::parse_rule!(@emit unguarded; rec $recog = $($tt)*)
    };
    (unguarded $recog:ident = $($tt:tt)*) => {
        $crate::parse_rule!(@emit unguarded; $recog = $($tt)*)
    };

    (catch rec $recog:ident = $($tt:tt)*) => {
        $crate::parse_rule!(@emit guarded; catch rec $recog = $($tt)*)
    };
    (catch $recog:ident = $($tt:tt)*) => {
        $crate::parse_rule!(@emit guarded; catch $recog = $($tt)*)
    };
    (rec $recog:ident = $($tt:tt)*) => {
        $crate::parse_rule!(@emit guarded; rec $recog = $($tt)*)
    };
    ($recog:ident = $($tt:tt)*) => {
        $crate::parse_rule!(@emit guarded; $recog = $($tt)*)
    };
}

/// The arm of one shared-descent group in a generated `DescentAltBlock`.
///
/// Evaluates to the member alternative to parse. The arm parses the shared
/// rule once with parse listeners muted (see
/// [`BaseParser::begin_neutral_parse`](crate::parser::BaseParser::begin_neutral_parse)),
/// reads the token after it, and selects the member alternative whose tail
/// starts with that token (or `default` otherwise). The subtree is kept for
/// the re-descent of that member (see `resume_take`).
#[doc(hidden)]
#[macro_export]
macro_rules! shared_descent {
    (
        $recog:ident,
        call_sites: $call_sites:expr,
        prefix: $prefix:expr,
        rule: $rule:expr,
        invoke: $invoke:ident ( $($arg:expr),* ),
        tails: { $($tail:pat => $tail_alt:expr),* $(,)? },
        default: $default:expr,
        fallback: $fallback:expr $(,)?
    ) => {{
        if !$recog.base.descent_ready() {
            $fallback
        } else {
            let neutral = $recog.base.begin_neutral_parse($call_sites, $prefix);
            match $recog.$invoke($($arg),*) {
                ::std::result::Result::Ok(node) => {
                    let token = $crate::int_stream::IntStream::la(&mut $recog.base.input, 1);
                    let alt: i32 = match token {
                        $($tail => $tail_alt,)*
                        _ => $default,
                    };
                    $recog.base.resume_neutral_parse(
                        neutral,
                        $crate::tree::NodeInner::as_node(node),
                        $rule,
                    );
                    alt
                }
                ::std::result::Result::Err(err) => {
                    $recog.base.abort_neutral_parse(neutral);
                    return ::std::result::Result::Err(err);
                }
            }
        }
    }};
}

#[macro_export]
macro_rules! impl_parser_recog {
    ($ext:ident, $nodekind:ident, $file:literal
     $(; sempred ($node:ty, $parser:ident) { $($srule:expr => $sfn:ident,)* })?
    ) => {
        impl<'input, 'arena, Input, TF>
            $crate::parser::ParserRecog<
                'input,
                'arena,
                $crate::parser::BaseParser<'input, 'arena, $ext<'input, 'arena>, $nodekind, Input, TF>,
                TF::Tok,
            > for $ext<'input, 'arena>
        where
            'input: 'arena,
            TF: $crate::token_factory::TokenFactory<'input, 'arena> + 'arena,
            Input: $crate::token_stream::TokenStream<'input, 'arena, TF> + 'arena,
        {
            fn get_atn_simulator_man(
                &self,
            ) -> &'static $crate::atn::ParserATNSimulatorManager {
                &ATN_SIMULATOR_MANAGER
            }
        }

        impl<'input, 'arena, Input, TF>
            $crate::recognizer::Actions<
                'input,
                'arena,
                $crate::parser::BaseParser<'input, 'arena, $ext<'input, 'arena>, $nodekind, Input, TF>,
                TF::Tok,
            > for $ext<'input, 'arena>
        where
            'input: 'arena,
            TF: $crate::token_factory::TokenFactory<'input, 'arena> + 'arena,
            Input: $crate::token_stream::TokenStream<'input, 'arena, TF> + 'arena,
        {
            fn get_grammar_file_name(&self) -> &str {
                $file
            }

            fn get_rule_names(&self) -> &[&str] {
                &ruleNames
            }

            fn get_vocabulary(&self) -> &dyn $crate::vocabulary::Vocabulary {
                &**VOCABULARY
            }

            $(
            fn sempred(
                _localctx: ::std::option::Option<&'arena $node>,
                rule_index: i32,
                pred_index: i32,
                recog: &mut $crate::parser::BaseParser<
                    'input,
                    'arena,
                    $ext<'input, 'arena>,
                    $nodekind,
                    Input,
                    TF,
                >,
            ) -> bool {
                match rule_index {
                    $(
                    $srule => $parser::<'input, 'arena, Input, TF>::$sfn(
                        _localctx.and_then(|x| x.as_rule_context()),
                        pred_index,
                        recog,
                    ),
                    )*
                    _ => true,
                }
            }
            )?
        }
    };
}

#[macro_export]
macro_rules! impl_lexer_recog {
    ($actions:ident, $file:literal
     $(; action { $($arule:expr => $afn:ident,)* })?
     $(; sempred { $($srule:expr => $sfn:ident,)* })?
     $(; extend { $($extend:item)* })?
    ) => {
        impl<'input, 'arena, Input, TF>
            $crate::recognizer::Actions<
                'input,
                'arena,
                BaseLexerType<'input, 'arena, Input, TF>,
                TF::Tok,
            > for $actions
        where
            'input: 'arena,
            Input: $crate::char_stream::CharStream<'input>,
            TF: $crate::token_factory::TokenFactory<'input, 'arena> + 'arena,
        {
            $(
            fn action(
                _localctx: ::std::option::Option<
                    &'arena $crate::rule_context::EmptyRuleNode<'input, 'arena, TF::Tok>,
                >,
                rule_index: i32,
                action_index: i32,
                recog: &mut BaseLexerType<'input, 'arena, Input, TF>,
            ) {
                match rule_index {
                    $(
                    $arule => $actions::$afn(action_index, recog),
                    )*
                    _ => {}
                }
            }
            )?

            $(
            fn sempred(
                _localctx: ::std::option::Option<
                    &'arena $crate::rule_context::EmptyRuleNode<'input, 'arena, TF::Tok>,
                >,
                rule_index: i32,
                pred_index: i32,
                recog: &mut BaseLexerType<'input, 'arena, Input, TF>,
            ) -> bool {
                match rule_index {
                    $(
                    $srule => $actions::$sfn(pred_index, recog),
                    )*
                    _ => true,
                }
            }
            )?
        }

        impl<'input, 'arena, Input, TF>
            $crate::lexer::LexerRecog<'input, 'arena, TF, BaseLexerType<'input, 'arena, Input, TF>>
            for $actions
        where
            'input: 'arena,
            Input: $crate::char_stream::CharStream<'input>,
            TF: $crate::token_factory::TokenFactory<'input, 'arena> + 'arena,
        {
            $($($extend)*)?

            fn get_rule_names(&self) -> &'static [&'static str] {
                &ruleNames
            }

            fn get_literal_names(&self) -> &[::std::option::Option<&str>] {
                &_LITERAL_NAMES
            }

            fn get_symbolic_names(&self) -> &[::std::option::Option<&str>] {
                &_SYMBOLIC_NAMES
            }

            fn get_grammar_file_name(&self) -> &'static str {
                $file
            }

            fn get_atn_simulator_man(
                &self,
            ) -> &'static $crate::atn::LexerATNSimulatorManager {
                &ATN_SIMULATOR_MANAGER
            }
        }
    };
}

#[cfg(all(test, feature = "stacker"))]
mod stacker_tests {
    use std::cell::Cell;

    use crate::errors::ANTLRError;
    use crate::run_rule_body;

    struct DropCounter<'a>(&'a Cell<usize>);

    impl Drop for DropCounter<'_> {
        fn drop(&mut self) {
            self.0.set(self.0.get() + 1);
        }
    }

    #[test]
    fn run_rule_body_ok_err_and_drop() {
        let drops = Cell::new(0);
        let guard = DropCounter(&drops);

        let res = run_rule_body(|| {
            let _moved = guard;
            Ok(())
        });
        assert!(res.is_ok());
        assert_eq!(drops.get(), 1);

        let drops = Cell::new(0);
        let guard = DropCounter(&drops);
        let err = run_rule_body(|| {
            let _moved = guard;
            Err(ANTLRError::custom_error(String::from("boom")))
        });
        assert!(err.is_err());
        assert_eq!(drops.get(), 1);
    }

    #[cfg(panic = "unwind")]
    #[test]
    fn run_rule_body_panic_drops_captures_once() {
        use std::panic::{self, AssertUnwindSafe};

        let drops = Cell::new(0);
        let guard = DropCounter(&drops);
        let res = panic::catch_unwind(AssertUnwindSafe(|| {
            let _ = run_rule_body(|| {
                let _moved = guard;
                panic!("rule panic");
            });
        }));
        assert!(res.is_err());
        assert_eq!(drops.get(), 1);
    }

    #[cfg(not(target_family = "wasm"))]
    #[test]
    fn grow_rule_stack_direct_ok_err_and_panic() {
        use crate::grow_rule_stack;

        let mut called = false;
        let ok = grow_rule_stack(&mut || {
            called = true;
            Ok(())
        });
        assert!(ok.is_ok());
        assert!(called);

        let err = grow_rule_stack(&mut || Err(ANTLRError::custom_error(String::from("err"))));
        assert!(err.is_err());

        #[cfg(panic = "unwind")]
        {
            use std::panic::{self, AssertUnwindSafe};

            let drops = Cell::new(0_usize);
            let res = panic::catch_unwind(AssertUnwindSafe(|| {
                let _ = grow_rule_stack(&mut || {
                    let _guard = DropCounter(&drops);
                    panic!("grown stack panic");
                });
            }));
            assert!(res.is_err());
            assert_eq!(drops.get(), 1);
        }
    }

    #[cfg(not(target_family = "wasm"))]
    #[test]
    fn run_rule_body_deep_recursion_switches_stack() {
        fn recurse(depth: usize, acc: &mut usize) -> Result<(), ANTLRError> {
            let pad = std::hint::black_box([depth as u8; 4096]);
            std::hint::black_box(pad[0]);
            if depth == 0 {
                Ok(())
            } else {
                *acc += 1;
                run_rule_body(|| recurse(depth - 1, acc))
            }
        }

        let handle = std::thread::Builder::new()
            .stack_size(256 * 1024)
            .spawn(|| {
                let mut acc = 0;
                recurse(500, &mut acc).unwrap();
                acc
            })
            .unwrap();
        assert_eq!(handle.join().unwrap(), 500);
    }
}

#[cfg(test)]
mod parse_rule_tests {
    use crate::errors::ANTLRError;

    #[derive(Clone, Copy)]
    struct MockCtx(usize);

    impl MockCtx {
        unsafe fn as_rule_context_unchecked(self) -> usize {
            self.0
        }
    }

    struct MockBase {
        state: i32,
        entered: Vec<(usize, i32, usize, Option<i32>)>,
        exited: usize,
        unrolled: usize,
    }

    impl MockBase {
        fn new() -> Self {
            Self {
                state: 7,
                entered: Vec::new(),
                exited: 0,
                unrolled: 0,
            }
        }

        fn ctx(&self) -> Option<MockCtx> {
            Some(MockCtx(1))
        }

        fn get_state(&self) -> i32 {
            self.state
        }

        fn enter_rule(&mut self, ctx: MockCtx, state: i32, rule: usize) -> Result<(), ANTLRError> {
            self.entered.push((ctx.0, state, rule, None));
            Ok(())
        }

        fn enter_recursion_rule(
            &mut self,
            ctx: MockCtx,
            state: i32,
            rule: usize,
            prec: i32,
        ) -> Result<(), ANTLRError> {
            self.entered.push((ctx.0, state, rule, Some(prec)));
            Ok(())
        }

        fn exit_rule(&mut self) -> Result<MockCtx, ANTLRError> {
            self.exited += 1;
            Ok(MockCtx(42))
        }

        fn unroll_recursion_context(
            &mut self,
            _parent: Option<MockCtx>,
        ) -> Result<MockCtx, ANTLRError> {
            self.unrolled += 1;
            Ok(MockCtx(99))
        }
    }

    struct MockErrHandler {
        handled: usize,
    }

    impl MockErrHandler {
        fn handle_rule_error(
            &mut self,
            _base: &mut MockBase,
            _e: ANTLRError,
        ) -> Result<(), ANTLRError> {
            self.handled += 1;
            Ok(())
        }
    }

    struct MockParser {
        base: MockBase,
        err_handler: MockErrHandler,
    }

    impl MockParser {
        fn new() -> Self {
            Self {
                base: MockBase::new(),
                err_handler: MockErrHandler { handled: 0 },
            }
        }

        fn plain_unguarded(&mut self, fail: bool) -> Result<usize, ANTLRError> {
            crate::parse_rule!(unguarded recog = self, _parentctx, MockCtx, 0, 10, |_parentctx| Ok::<_, ANTLRError>(MockCtx(2)); {
                let _ = recog.base.get_state();
                if fail {
                    return Err(ANTLRError::custom_error(String::from("err")));
                }
            })
        }

        fn rec_unguarded(&mut self, _p: i32, fail: bool) -> Result<usize, ANTLRError> {
            crate::parse_rule!(unguarded rec recog = self, _parentctx, _parentstate, MockCtx, 1, 11, |_parentctx| Ok::<_, ANTLRError>(MockCtx(3)); _p; {
                if fail {
                    return Err(ANTLRError::custom_error(String::from("err")));
                }
            })
        }

        fn catch_unguarded(
            &mut self,
            caught: &mut bool,
            finally_ran: &mut bool,
            fail: bool,
        ) -> Result<usize, ANTLRError> {
            crate::parse_rule!(unguarded catch recog = self, _parentctx, MockCtx, 2, 12, |_parentctx| Ok::<_, ANTLRError>(MockCtx(4)); {
                if fail {
                    return Err(ANTLRError::custom_error(String::from("err")));
                }
            }; [Err(_) if !*caught => { *caught = true; }]; [*finally_ran = true;])
        }

        fn catch_rec_unguarded(
            &mut self,
            _p: i32,
            finally_ran: &mut bool,
            fail: bool,
        ) -> Result<usize, ANTLRError> {
            crate::parse_rule!(unguarded catch rec recog = self, _parentctx, _parentstate, MockCtx, 3, 13, |_parentctx| Ok::<_, ANTLRError>(MockCtx(5)); _p; {
                if fail {
                    return Err(ANTLRError::custom_error(String::from("err")));
                }
            }; []; [*finally_ran = true;])
        }

        fn plain_guarded(&mut self) -> Result<usize, ANTLRError> {
            crate::parse_rule!(recog = self, _parentctx, MockCtx, 4, 14, |_parentctx| Ok::<_, ANTLRError>(MockCtx(6)); {
                let _ = recog.base.get_state();
            })
        }
    }

    #[test]
    fn parse_rule_unguarded_all_four_arms() {
        let mut p = MockParser::new();

        assert_eq!(p.plain_unguarded(false).unwrap(), 42);
        assert_eq!(p.plain_unguarded(true).unwrap(), 42);
        assert_eq!(p.rec_unguarded(3, false).unwrap(), 99);
        assert_eq!(p.rec_unguarded(4, true).unwrap(), 99);

        let mut caught = false;
        let mut fin1 = false;
        assert_eq!(p.catch_unguarded(&mut caught, &mut fin1, true).unwrap(), 42);
        assert!(caught);
        assert!(fin1);

        let mut fin2 = false;
        assert_eq!(p.catch_rec_unguarded(5, &mut fin2, true).unwrap(), 99);
        assert!(fin2);

        assert_eq!(p.plain_guarded().unwrap(), 42);

        assert_eq!(p.base.exited, 4);
        assert_eq!(p.base.unrolled, 3);
        assert_eq!(p.err_handler.handled, 3);
    }
}
