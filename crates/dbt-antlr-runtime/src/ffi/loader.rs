//! Dynamic and linked vtable loader for the `dbt_antlr_runtime::ffi` C ABI.

use std::error::Error;
use std::ffi::{c_void, CStr};
use std::fmt;
use std::mem::{align_of, size_of};

use super::abi::{
    antlr_abi_version, antlr_grammar_info, antlr_grammar_lookup, antlr_lex,
    antlr_node_to_string_tree, antlr_parse, antlr_session_free, antlr_session_info,
    antlr_set_arena_allocation_limit, antlr_string_free, antlr_token_location,
    antlr_token_text_fallback, AbiVersionFn, GrammarInfoFn, GrammarLookupFn, LexEntryFn,
    NodeToStringTreeFn, ParseEntryFn, SessionFreeFn, SessionInfoFn, SetArenaAllocationLimitFn,
    StringFreeFn, TokenLocationFn, TokenTextFallbackFn,
};
use super::overlay::ANTLR_ABI_VERSION;

/// An error returned while opening a bundle or resolving its C ABI symbols.
#[derive(Debug, PartialEq, Eq)]
pub enum LoadError<E = Box<dyn Error + Send + Sync>> {
    /// Opening the shared library failed.
    Open {
        /// The error from the dynamic loader.
        source: E,
    },
    /// Resolving a required C ABI symbol failed.
    Symbol {
        /// The name of the C ABI symbol.
        symbol: &'static str,
        /// The error from the symbol loader.
        source: E,
    },
    /// The symbol loader returned a NULL pointer for a required C ABI symbol.
    NullSymbol {
        /// The name of the C ABI symbol.
        symbol: &'static str,
    },
    /// The bundle reports a different C ABI version than this runtime expects.
    AbiMismatch {
        /// The ABI version that this runtime expects ([`ANTLR_ABI_VERSION`]).
        expected: u32,
        /// The ABI version that `antlr_abi_version` returned.
        actual: u32,
    },
}

impl<E> LoadError<E> {
    /// Converts the underlying loader error type with `f`.
    pub fn map_source<F>(self, f: impl FnOnce(E) -> F) -> LoadError<F> {
        match self {
            Self::Open { source } => LoadError::Open { source: f(source) },
            Self::Symbol { symbol, source } => LoadError::Symbol {
                symbol,
                source: f(source),
            },
            Self::NullSymbol { symbol } => LoadError::NullSymbol { symbol },
            Self::AbiMismatch { expected, actual } => LoadError::AbiMismatch { expected, actual },
        }
    }
}

impl<E: fmt::Display> fmt::Display for LoadError<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Open { source } => write!(f, "failed to open grammar bundle: {source}"),
            Self::Symbol { symbol, source } => {
                write!(f, "failed to resolve C ABI symbol `{symbol}`: {source}")
            }
            Self::NullSymbol { symbol } => {
                write!(f, "C ABI symbol `{symbol}` resolved to a NULL pointer")
            }
            Self::AbiMismatch { expected, actual } => write!(
                f,
                "grammar bundle ABI version mismatch: expected {expected}, found {actual}"
            ),
        }
    }
}

impl<E: Error + 'static> Error for LoadError<E> {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Open { source } | Self::Symbol { source, .. } => Some(source),
            Self::NullSymbol { .. } | Self::AbiMismatch { .. } => None,
        }
    }
}

/// The 12-entry C ABI function-pointer vtable of a grammar bundle.
#[derive(Clone, Copy, Debug)]
pub struct BundleApi {
    /// See [`antlr_abi_version`].
    pub abi_version: AbiVersionFn,
    /// See [`antlr_grammar_lookup`].
    pub grammar_lookup: GrammarLookupFn,
    /// See [`antlr_grammar_info`].
    pub grammar_info: GrammarInfoFn,
    /// See [`antlr_parse`].
    pub parse: ParseEntryFn,
    /// See [`antlr_lex`].
    pub lex: LexEntryFn,
    /// See [`antlr_node_to_string_tree`].
    pub node_to_string_tree: NodeToStringTreeFn,
    /// See [`antlr_session_info`].
    pub session_info: SessionInfoFn,
    /// See [`antlr_session_free`].
    pub session_free: SessionFreeFn,
    /// See [`antlr_token_location`].
    pub token_location: TokenLocationFn,
    /// See [`antlr_token_text_fallback`].
    pub token_text_fallback: TokenTextFallbackFn,
    /// See [`antlr_string_free`].
    pub string_free: StringFreeFn,
    /// See [`antlr_set_arena_allocation_limit`].
    pub set_arena_allocation_limit: SetArenaAllocationLimitFn,
}

impl BundleApi {
    /// Resolves all C ABI entry points through `load` and verifies the ABI
    /// version handshake.
    ///
    /// This function resolves `antlr_abi_version` first and compares its return
    /// value with [`ANTLR_ABI_VERSION`] before resolving any other symbol.
    ///
    /// # Errors
    ///
    /// Returns [`LoadError::Symbol`] if `load` fails, [`LoadError::NullSymbol`]
    /// if `load` returns NULL, or [`LoadError::AbiMismatch`] if
    /// `antlr_abi_version` returns a value other than [`ANTLR_ABI_VERSION`].
    ///
    /// # Safety
    ///
    /// For each symbol name that `load` receives, every non-null pointer that
    /// `load` returns must point to a valid C ABI function with the matching
    /// signature from `include/antlr.h`, and those functions must remain valid
    /// for as long as the returned [`BundleApi`] is used.
    pub unsafe fn from_loader<E>(
        mut load: impl FnMut(&CStr) -> Result<*const c_void, E>,
    ) -> Result<Self, LoadError<E>> {
        // SAFETY: Caller guarantees `load` returns a valid `AbiVersionFn`.
        let abi_version: AbiVersionFn = unsafe { load_fn(&mut load, c"antlr_abi_version")? };
        // SAFETY: `abi_version` is a valid `extern "C" fn() -> u32`.
        let actual = unsafe { abi_version() };
        if actual != ANTLR_ABI_VERSION {
            return Err(LoadError::AbiMismatch {
                expected: ANTLR_ABI_VERSION,
                actual,
            });
        }
        // SAFETY: Caller guarantees `load` returns valid pointers for each symbol.
        unsafe {
            Ok(Self {
                abi_version,
                grammar_lookup: load_fn(&mut load, c"antlr_grammar_lookup")?,
                grammar_info: load_fn(&mut load, c"antlr_grammar_info")?,
                parse: load_fn(&mut load, c"antlr_parse")?,
                lex: load_fn(&mut load, c"antlr_lex")?,
                node_to_string_tree: load_fn(&mut load, c"antlr_node_to_string_tree")?,
                session_info: load_fn(&mut load, c"antlr_session_info")?,
                session_free: load_fn(&mut load, c"antlr_session_free")?,
                token_location: load_fn(&mut load, c"antlr_token_location")?,
                token_text_fallback: load_fn(&mut load, c"antlr_token_text_fallback")?,
                string_free: load_fn(&mut load, c"antlr_string_free")?,
                set_arena_allocation_limit: load_fn(
                    &mut load,
                    c"antlr_set_arena_allocation_limit",
                )?,
            })
        }
    }

    /// Binds the statically linked C ABI entry points and verifies the ABI
    /// version handshake.
    ///
    /// # Errors
    ///
    /// Returns [`LoadError::AbiMismatch`] if `antlr_abi_version` returns a
    /// value other than [`ANTLR_ABI_VERSION`].
    ///
    /// # Safety
    ///
    /// The binary must link a grammar bundle that exports the `antlr_*` C ABI
    /// symbols.
    #[inline]
    pub unsafe fn from_linked() -> Result<Self, LoadError> {
        // SAFETY: Caller guarantees the linked binary exports `antlr_abi_version`.
        let actual = unsafe { antlr_abi_version() };
        if actual != ANTLR_ABI_VERSION {
            return Err(LoadError::AbiMismatch {
                expected: ANTLR_ABI_VERSION,
                actual,
            });
        }
        Ok(Self {
            abi_version: antlr_abi_version,
            grammar_lookup: antlr_grammar_lookup,
            grammar_info: antlr_grammar_info,
            parse: antlr_parse,
            lex: antlr_lex,
            node_to_string_tree: antlr_node_to_string_tree,
            session_info: antlr_session_info,
            session_free: antlr_session_free,
            token_location: antlr_token_location,
            token_text_fallback: antlr_token_text_fallback,
            string_free: antlr_string_free,
            set_arena_allocation_limit: antlr_set_arena_allocation_limit,
        })
    }

    /// Resolves all C ABI entry points from an open [`libloading::Library`].
    ///
    /// # Errors
    ///
    /// Returns [`LoadError::Symbol`] if a symbol cannot be resolved,
    /// [`LoadError::NullSymbol`] if a symbol resolves to NULL, or
    /// [`LoadError::AbiMismatch`] if `antlr_abi_version` does not equal
    /// [`ANTLR_ABI_VERSION`].
    ///
    /// # Safety
    ///
    /// `library` must be a `dbt_antlr_runtime::ffi` bundle compiled with
    /// compatible C ABI symbols, and `library` must stay loaded for as long as
    /// the returned [`BundleApi`] is used.
    #[cfg(all(feature = "ffi-dlopen", not(target_family = "wasm")))]
    pub unsafe fn from_library(
        library: &libloading::Library,
    ) -> Result<Self, LoadError<libloading::Error>> {
        // SAFETY: Caller guarantees `library` exports valid `antlr_*` symbols
        // and outlives the returned `BundleApi`.
        unsafe {
            Self::from_loader(|name| {
                let symbol: libloading::Symbol<'_, *const c_void> =
                    library.get(name.to_bytes_with_nul())?;
                Ok(*symbol)
            })
        }
    }
}

unsafe fn load_fn<F, E>(
    load: &mut impl FnMut(&CStr) -> Result<*const c_void, E>,
    name: &'static CStr,
) -> Result<F, LoadError<E>> {
    let symbol = name.to_str().expect("ASCII C ABI symbol name");
    let ptr = load(name).map_err(|source| LoadError::Symbol { symbol, source })?;
    if ptr.is_null() {
        return Err(LoadError::NullSymbol { symbol });
    }
    const {
        assert!(size_of::<F>() == size_of::<*const c_void>());
        assert!(align_of::<F>() == align_of::<*const c_void>());
    }
    // SAFETY: Caller guarantees `ptr` is a non-null function pointer of type `F`.
    Ok(unsafe { std::mem::transmute_copy(&ptr) })
}

#[cfg(test)]
mod tests {
    use std::ffi::c_char;
    use std::ptr;

    use super::*;
    use crate::ffi::grammar::AntlrGrammarInfo;
    use crate::ffi::overlay::{AntlrToken, AntlrTreeNode};
    use crate::ffi::session::{AntlrSession, AntlrSessionInfo};

    extern "C" fn mock_abi_ok() -> u32 {
        ANTLR_ABI_VERSION
    }
    extern "C" fn mock_abi_wrong() -> u32 {
        ANTLR_ABI_VERSION + 1
    }
    unsafe extern "C" fn mock_grammar_lookup(_: *const c_char, _: usize) -> i32 {
        7
    }
    extern "C" fn mock_grammar_info(_: i32) -> *const AntlrGrammarInfo {
        ptr::null()
    }
    unsafe extern "C" fn mock_parse(
        _: i32,
        _: u32,
        _: *const c_char,
        _: usize,
    ) -> *mut AntlrSession {
        ptr::null_mut()
    }
    unsafe extern "C" fn mock_lex(_: i32, _: u32, _: *const c_char, _: usize) -> *mut AntlrSession {
        ptr::null_mut()
    }
    unsafe extern "C" fn mock_node_to_string_tree(
        _: *const AntlrSession,
        _: *const AntlrTreeNode,
        _: *mut usize,
    ) -> *mut c_char {
        ptr::null_mut()
    }
    unsafe extern "C" fn mock_session_info(_: *const AntlrSession) -> *const AntlrSessionInfo {
        ptr::null()
    }
    unsafe extern "C" fn mock_session_free(_: *mut AntlrSession) {}
    unsafe extern "C" fn mock_token_location(
        _: *const AntlrToken,
        _: *mut u32,
        _: *mut i32,
    ) -> bool {
        false
    }
    unsafe extern "C" fn mock_token_text_fallback(
        _: *const AntlrToken,
        _: *mut usize,
    ) -> *const c_char {
        ptr::null()
    }
    unsafe extern "C" fn mock_string_free(_: *mut c_char, _: usize) {}
    extern "C" fn mock_set_arena_limit(_: usize) -> bool {
        true
    }

    fn resolve_mock(name: &CStr, abi_fn: AbiVersionFn) -> Result<*const c_void, &'static str> {
        let ptr = match name.to_str().unwrap() {
            "antlr_abi_version" => abi_fn as *const c_void,
            "antlr_grammar_lookup" => mock_grammar_lookup as *const c_void,
            "antlr_grammar_info" => mock_grammar_info as *const c_void,
            "antlr_parse" => mock_parse as *const c_void,
            "antlr_lex" => mock_lex as *const c_void,
            "antlr_node_to_string_tree" => mock_node_to_string_tree as *const c_void,
            "antlr_session_info" => mock_session_info as *const c_void,
            "antlr_session_free" => mock_session_free as *const c_void,
            "antlr_token_location" => mock_token_location as *const c_void,
            "antlr_token_text_fallback" => mock_token_text_fallback as *const c_void,
            "antlr_string_free" => mock_string_free as *const c_void,
            "antlr_set_arena_allocation_limit" => mock_set_arena_limit as *const c_void,
            _ => return Err("unknown symbol"),
        };
        Ok(ptr)
    }

    #[test]
    fn from_loader_resolves_all_symbols_after_abi_check() {
        let mut requested = Vec::new();
        let api = unsafe {
            BundleApi::from_loader(|name| {
                requested.push(name.to_str().unwrap().to_owned());
                resolve_mock(name, mock_abi_ok)
            })
        }
        .expect("all symbols resolve");

        assert_eq!(requested.len(), 12);
        assert_eq!(requested[0], "antlr_abi_version");
        assert_eq!(unsafe { (api.abi_version)() }, ANTLR_ABI_VERSION);
        assert_eq!(unsafe { (api.grammar_lookup)(ptr::null(), 0) }, 7);
        assert!(unsafe { (api.set_arena_allocation_limit)(0) });
    }

    #[test]
    fn from_loader_stops_on_abi_mismatch_before_resolving_other_symbols() {
        let mut requested = Vec::new();
        let err = unsafe {
            BundleApi::from_loader(|name| {
                requested.push(name.to_str().unwrap().to_owned());
                resolve_mock(name, mock_abi_wrong)
            })
        }
        .unwrap_err();

        assert_eq!(
            err,
            LoadError::AbiMismatch {
                expected: ANTLR_ABI_VERSION,
                actual: ANTLR_ABI_VERSION + 1,
            }
        );
        assert_eq!(requested, ["antlr_abi_version"]);
        assert!(err.to_string().contains("ABI version mismatch"));
    }

    #[test]
    fn from_loader_reports_missing_and_null_symbols() {
        let missing = unsafe {
            BundleApi::from_loader(|name| {
                if name == c"antlr_parse" {
                    Err("missing")
                } else {
                    resolve_mock(name, mock_abi_ok)
                }
            })
        }
        .unwrap_err();
        assert_eq!(
            missing,
            LoadError::Symbol {
                symbol: "antlr_parse",
                source: "missing",
            }
        );
        assert!(missing.to_string().contains("antlr_parse"));

        let null_sym = unsafe {
            BundleApi::from_loader(|name| {
                if name == c"antlr_lex" {
                    Ok(ptr::null())
                } else {
                    resolve_mock(name, mock_abi_ok)
                }
            })
        }
        .unwrap_err();
        assert_eq!(
            null_sym,
            LoadError::NullSymbol {
                symbol: "antlr_lex",
            }
        );
        assert!(null_sym.to_string().contains("antlr_lex"));

        let mapped: LoadError<String> = missing.map_source(str::to_owned);
        assert_eq!(
            mapped,
            LoadError::Symbol {
                symbol: "antlr_parse",
                source: "missing".to_owned(),
            }
        );
    }
}
