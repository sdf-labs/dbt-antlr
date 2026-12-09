// SPDX-License-Identifier: BSD-3-Clause
// Copyright (c) 2026 Bo Lin
//! Shared helpers for the integration tests.

use std::path::{Path, PathBuf};

pub(crate) fn grammars_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../dbt-antlr-runtime/grammars")
        .canonicalize()
        .expect("grammars directory exists")
}
