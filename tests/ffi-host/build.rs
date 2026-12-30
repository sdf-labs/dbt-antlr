use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");

    for (grammar, lib_dir) in [
        ("../../crates/dbt-antlr-runtime/grammars/CSV.g4", None),
        ("../../crates/dbt-antlr-runtime/grammars/Labels.g4", None),
        ("../ffi-bundle/grammars/KeywordsLexer.g4", None),
        (
            "../ffi-bundle/grammars/KeywordsParser.g4",
            Some("../ffi-bundle/grammars"),
        ),
        ("../ffi-bundle/grammars/LabelKinds.g4", None),
    ] {
        let mut config = dbt_antlr_codegen::Config::new(grammar);
        config.ffi_client_only(true);
        if let Some(dir) = lib_dir {
            config.lib_dir(dir);
        }
        config
            .generate()
            .unwrap_or_else(|err| panic!("failed to generate client for {grammar}: {err}"));
    }

    build_bad_abi_mock_cdylib();
}

fn build_bad_abi_mock_cdylib() {
    let out_dir = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR is set"));
    let src_path = out_dir.join("bad_abi_mock.rs");
    fs::write(
        &src_path,
        "#[unsafe(no_mangle)]\npub extern \"C\" fn antlr_abi_version() -> u32 {\n    999\n}\n",
    )
    .expect("write bad_abi_mock.rs");

    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let (prefix, suffix) = match target_os.as_str() {
        "windows" => ("", ".dll"),
        "macos" => ("lib", ".dylib"),
        _ => ("lib", ".so"),
    };
    let lib_path = out_dir.join(format!("{prefix}bad_abi_mock{suffix}"));

    let rustc = env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
    let mut cmd = Command::new(rustc);
    cmd.arg("--crate-type=cdylib")
        .arg("--edition=2024")
        .arg(&src_path)
        .arg("-o")
        .arg(&lib_path);

    let target = env::var("TARGET").ok();
    let host = env::var("HOST").ok();
    if let (Some(target), Some(host)) = (target, host)
        && target != host
    {
        cmd.arg("--target").arg(target);
    }

    let output = cmd.output().expect("invoke rustc for bad_abi_mock cdylib");
    assert!(
        output.status.success(),
        "rustc failed to build bad_abi_mock cdylib:\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );

    println!("cargo:rustc-env=BAD_ABI_CDYLIB={}", lib_path.display());
}
