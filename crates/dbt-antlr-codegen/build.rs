// SPDX-License-Identifier: BSD-3-Clause
// Copyright (c) 2026 Bo Lin
//! Sets `DBT_ANTLR_CODEGEN_BUILD_VERSION`, the version that the command line
//! shows. A build from a release tag shows the package version. Other builds
//! from the dbt-antlr git repository show `git describe` output without the
//! tag prefix, for example `0.13.0-1-g8294dd1`. All other builds (crates.io,
//! source archives, no `git` command) show the package version.

use std::path::{Path, PathBuf};
use std::process::Command;

const TAG_PREFIX: &str = "dbt-antlr-codegen-v";
const REPO_PATH: &str = "crates/dbt-antlr-codegen/";

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let package_version = std::env::var("CARGO_PKG_VERSION").expect("cargo sets CARGO_PKG_VERSION");
    let manifest_dir = PathBuf::from(
        std::env::var_os("CARGO_MANIFEST_DIR").expect("cargo sets CARGO_MANIFEST_DIR"),
    );
    let packaged = manifest_dir.join(".cargo_vcs_info.json").exists();
    let version = if packaged {
        None
    } else {
        git_version(&manifest_dir, &package_version)
    };
    println!(
        "cargo:rustc-env=DBT_ANTLR_CODEGEN_BUILD_VERSION={}",
        version.unwrap_or(package_version)
    );
}

fn git_version(dir: &Path, package_version: &str) -> Option<String> {
    if git(dir, &["rev-parse", "--show-prefix"])? != REPO_PATH {
        return None;
    }
    watch_git_state(dir)?;
    let pattern = format!("{TAG_PREFIX}*");
    if let Some(described) = git(dir, &["describe", "--tags", "--match", &pattern])
        && let Some(version) = described.strip_prefix(TAG_PREFIX)
    {
        return Some(version.to_owned());
    }
    let hash = git(dir, &["rev-parse", "--short", "HEAD"])?;
    Some(format!("{package_version}-g{hash}"))
}

fn watch_git_state(dir: &Path) -> Option<()> {
    let head_ref = git(dir, &["rev-parse", "--symbolic-full-name", "HEAD"])?;
    let mut args = vec!["rev-parse"];
    for name in ["HEAD", "logs/HEAD", "packed-refs", "refs/tags", &head_ref] {
        args.extend(["--git-path", name]);
    }
    for path in git(dir, &args)?.lines() {
        let path = dir.join(path);
        if path.exists() {
            println!("cargo:rerun-if-changed={}", path.display());
        }
    }
    Some(())
}

fn git(dir: &Path, args: &[&str]) -> Option<String> {
    let output = Command::new("git")
        .args(args)
        .current_dir(dir)
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let stdout = String::from_utf8(output.stdout).ok()?;
    Some(stdout.trim().to_owned())
}
