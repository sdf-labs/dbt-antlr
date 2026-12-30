//! Loaded bundle handle (`GrammarBundle`) with `Arc`-backed library keepalive
//! and cached grammar descriptors.

use std::any::Any;
use std::convert::Infallible;
use std::ffi::c_char;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::sync::{Arc, RwLock};

use rustc_hash::FxHashMap;

use crate::ffi::loader::{BundleApi, LoadError};
use crate::ffi::overlay::ANTLR_ABI_VERSION;

use super::error::GrammarError;
use super::grammar::{Grammar, GrammarInner};

pub(crate) struct BundleInner {
    pub(crate) api: BundleApi,
    // Field order matters: `grammars` must drop before `_keepalive` so that no
    // `GrammarInner` reference into static library data can outlive `dlclose`.
    grammars: RwLock<FxHashMap<String, Arc<GrammarInner>>>,
    _keepalive: Option<Box<dyn Any + Send + Sync>>,
}

/// A loaded native grammar bundle with its C ABI function table.
///
/// `Clone` increments one `Arc` count. Every [`Grammar`],
/// [`ParseSession`](super::ParseSession), and [`LexSession`](super::LexSession)
/// retains a handle to the bundle, so that a dynamically loaded library stays
/// in memory until every derived object drops.
#[derive(Clone)]
pub struct GrammarBundle {
    inner: Arc<BundleInner>,
}

impl GrammarBundle {
    /// Opens a shared library at `path`, makes sure that its ABI version equals
    /// [`ANTLR_ABI_VERSION`], and binds all `antlr_*` C ABI symbols.
    ///
    /// # Safety
    ///
    /// `path` must point to a valid shared library that is safe to load into
    /// this process, and whose exported `antlr_*` symbols obey the C ABI
    /// contract of `dbt_antlr_runtime::ffi`.
    #[cfg(all(feature = "ffi-dlopen", not(target_family = "wasm")))]
    pub unsafe fn open(
        path: impl AsRef<std::ffi::OsStr>,
    ) -> Result<Self, LoadError<libloading::Error>> {
        // SAFETY: The caller guarantees that loading the shared library at `path`
        // is safe.
        let lib = unsafe { libloading::Library::new(path) }
            .map_err(|source| LoadError::Open { source })?;
        // SAFETY: The caller guarantees that the library exports valid `antlr_*` symbols.
        unsafe { Self::from_library(lib) }
    }

    /// Binds all `antlr_*` C ABI symbols from an already opened
    /// [`libloading::Library`] and keeps `lib` alive for the lifetime of this
    /// bundle.
    ///
    /// # Safety
    ///
    /// Every exported `antlr_*` symbol in `lib` must match the C ABI signatures
    /// and thread-safety contract of `dbt_antlr_runtime::ffi`.
    #[cfg(all(feature = "ffi-dlopen", not(target_family = "wasm")))]
    pub unsafe fn from_library(
        lib: libloading::Library,
    ) -> Result<Self, LoadError<libloading::Error>> {
        // SAFETY: The caller guarantees that `lib` exports valid `antlr_*` symbols.
        let api = unsafe { BundleApi::from_library(&lib)? };
        Ok(Self::new_unchecked(api, Some(Box::new(lib))))
    }

    /// Creates a bundle from a caller-supplied [`BundleApi`] vtable.
    ///
    /// Makes sure that the ABI version equals [`ANTLR_ABI_VERSION`].
    ///
    /// # Safety
    ///
    /// All function pointers in `api` must remain valid for the full lifetime
    /// of this [`GrammarBundle`] and all derived objects. Each function must
    /// obey the C ABI contract of `dbt_antlr_runtime::ffi`.
    pub unsafe fn from_api(api: BundleApi) -> Result<Self, LoadError<Infallible>> {
        check_api_version(&api)?;
        Ok(Self::new_unchecked(api, None))
    }

    /// Creates a bundle from a caller-supplied [`BundleApi`] vtable and an
    /// owner value that keeps the backing library loaded.
    ///
    /// `keepalive` drops after all cached grammar descriptors and all live
    /// sessions from this bundle have dropped.
    ///
    /// # Safety
    ///
    /// All function pointers in `api` must remain valid at least until
    /// `keepalive` drops, and must obey the C ABI contract of
    /// `dbt_antlr_runtime::ffi`.
    pub unsafe fn from_api_with_keepalive<K>(
        api: BundleApi,
        keepalive: K,
    ) -> Result<Self, LoadError<Infallible>>
    where
        K: Any + Send + Sync + 'static,
    {
        check_api_version(&api)?;
        Ok(Self::new_unchecked(api, Some(Box::new(keepalive))))
    }

    /// Binds the statically linked `antlr_*` C ABI symbols of this binary.
    ///
    /// Makes sure that the ABI version equals [`ANTLR_ABI_VERSION`].
    ///
    /// # Safety
    ///
    /// The binary must link a single bundle that exports the `antlr_*` C ABI
    /// symbols with `dbt_antlr_runtime::ffi::export_grammars!`.
    #[inline]
    pub unsafe fn from_linked() -> Result<Self, LoadError<Infallible>> {
        // SAFETY: The caller guarantees linked `antlr_*` symbols obey the C ABI.
        let api = unsafe { BundleApi::from_linked()? };
        Ok(Self::new_unchecked(api, None))
    }

    fn new_unchecked(api: BundleApi, keepalive: Option<Box<dyn Any + Send + Sync>>) -> Self {
        Self {
            inner: Arc::new(BundleInner {
                api,
                grammars: RwLock::new(FxHashMap::default()),
                _keepalive: keepalive,
            }),
        }
    }

    /// Returns the underlying C ABI function table.
    #[inline]
    pub fn api(&self) -> BundleApi {
        self.inner.api
    }

    /// Looks up the exported grammar named `name`, validates its static
    /// descriptor once, and returns a cached [`Grammar`] handle.
    pub fn grammar(&self, name: &str) -> Result<Grammar, GrammarError> {
        {
            let cache = self
                .inner
                .grammars
                .read()
                .unwrap_or_else(|poison| poison.into_inner());
            if let Some(inner) = cache.get(name) {
                return Ok(Grammar {
                    inner: Arc::clone(inner),
                    bundle: self.clone(),
                });
            }
        }

        // SAFETY: `name.as_ptr()` is valid for `name.len()` readable bytes.
        let grammar_id =
            unsafe { (self.inner.api.grammar_lookup)(name.as_ptr().cast::<c_char>(), name.len()) };
        if grammar_id < 0 {
            return Err(GrammarError::NotFound {
                name: name.to_owned(),
            });
        }

        // SAFETY: `self.inner.api.grammar_info` is a valid C ABI entry point.
        let info_ptr = unsafe { (self.inner.api.grammar_info)(grammar_id) };
        if info_ptr.is_null() {
            return Err(GrammarError::NullDescriptor {
                name: name.to_owned(),
                grammar_id,
            });
        }

        // SAFETY: `antlr_grammar_info` returns a pointer to static bundle data
        // that stays valid while this `GrammarBundle` is alive.
        unsafe { (*info_ptr).validate() }.map_err(|source| GrammarError::InvalidDescriptor {
            name: name.to_owned(),
            source,
        })?;

        // SAFETY: `validate` succeeded above, and `BundleInner` drops `grammars`
        // before `_keepalive`.
        let built =
            Arc::new(unsafe { GrammarInner::from_validated_info(grammar_id, name, info_ptr) });

        let mut cache = self
            .inner
            .grammars
            .write()
            .unwrap_or_else(|poison| poison.into_inner());
        let entry = Arc::clone(cache.entry(name.to_owned()).or_insert(built));
        Ok(Grammar {
            inner: entry,
            bundle: self.clone(),
        })
    }

    /// Sets the bundle-wide arena allocation limit in bytes for parses that
    /// start after this call.
    ///
    /// Pass `0` to remove the limit. Returns `false` when the bundle was built
    /// without the `arena-allocation-limit` feature of `dbt-antlr-runtime`.
    #[must_use]
    #[inline]
    pub fn set_arena_allocation_limit(&self, limit_bytes: usize) -> bool {
        // SAFETY: `self.inner.api.set_arena_allocation_limit` is a valid C ABI entry point.
        unsafe { (self.inner.api.set_arena_allocation_limit)(limit_bytes) }
    }
}

fn check_api_version(api: &BundleApi) -> Result<(), LoadError<Infallible>> {
    // SAFETY: `api.abi_version` is a valid C ABI entry point.
    let actual = unsafe { (api.abi_version)() };
    if actual != ANTLR_ABI_VERSION {
        return Err(LoadError::AbiMismatch {
            expected: ANTLR_ABI_VERSION,
            actual,
        });
    }
    Ok(())
}

impl PartialEq for GrammarBundle {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.inner, &other.inner)
    }
}

impl Eq for GrammarBundle {}

impl Hash for GrammarBundle {
    fn hash<H: Hasher>(&self, state: &mut H) {
        Arc::as_ptr(&self.inner).hash(state);
    }
}

impl fmt::Debug for GrammarBundle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("GrammarBundle")
            .field("api", &self.inner.api)
            .finish()
    }
}
