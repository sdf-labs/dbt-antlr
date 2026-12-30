use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{OnceLock, RwLock};
use std::thread;

use dbt_antlr_ffi_host::{
    csv_lexer, csv_parser, keywords_lexer, keywords_parser, labelkinds_lexer, labelkinds_parser,
    labels_lexer, labels_parser,
};
use dbt_antlr_runtime::ffi::ANTLR_ABI_VERSION;
use dbt_antlr_runtime::ffi::client::{
    BindError, GrammarBundle, LabelValue, LoadError, NodeView, ParseError, Tree,
};

struct BuiltBundles {
    v1: PathBuf,
    v2: PathBuf,
}

static BUNDLES: OnceLock<BuiltBundles> = OnceLock::new();
static ARENA_LIMIT_LOCK: RwLock<()> = RwLock::new(());

fn built_bundles() -> &'static BuiltBundles {
    BUNDLES.get_or_init(|| {
        let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let workspace_root = manifest_dir
            .parent()
            .and_then(Path::parent)
            .expect("tests/ffi-host sits two levels below workspace root");

        let base_target_dir = match env::var_os("CARGO_TARGET_DIR") {
            Some(dir) => {
                let path = PathBuf::from(dir);
                if path.is_absolute() {
                    path
                } else {
                    workspace_root.join(path)
                }
            }
            None => workspace_root.join("target"),
        };
        let bundle_target_dir = base_target_dir.join("ffi-host-bundles");

        let cargo = env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
        let output = Command::new(cargo)
            .current_dir(workspace_root)
            .arg("build")
            .arg("--manifest-path")
            .arg(workspace_root.join("Cargo.toml"))
            .arg("--target-dir")
            .arg(&bundle_target_dir)
            .arg("--lib")
            .arg("-p")
            .arg("dbt-antlr-ffi-test-bundle")
            .arg("--features")
            .arg("dbt-antlr-ffi-test-bundle/arena-allocation-limit")
            .arg("-p")
            .arg("dbt-antlr-ffi-test-bundle-v2")
            .output()
            .expect("invoke cargo build for FFI cdylib bundles");

        assert!(
            output.status.success(),
            "cargo build failed for FFI cdylib bundles:\nstdout:\n{}\nstderr:\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr),
        );

        let profile_dir = bundle_target_dir.join("debug");
        let prefix = env::consts::DLL_PREFIX;
        let suffix = env::consts::DLL_SUFFIX;
        let v1_name = format!("{prefix}dbt_antlr_ffi_test_bundle{suffix}");
        let v2_name = format!("{prefix}dbt_antlr_ffi_test_bundle_v2{suffix}");
        let built_v1 = profile_dir.join(&v1_name);
        let built_v2 = profile_dir.join(&v2_name);
        assert!(
            built_v1.is_file(),
            "expected v1 cdylib at {}",
            built_v1.display()
        );
        assert!(
            built_v2.is_file(),
            "expected v2 cdylib at {}",
            built_v2.display()
        );

        let proc_dir =
            env::temp_dir().join(format!("dbt-antlr-ffi-host-proc-{}", std::process::id()));
        fs::create_dir_all(&proc_dir).expect("create per-process cdylib copy directory");
        let v1 = proc_dir.join(&v1_name);
        let v2 = proc_dir.join(&v2_name);
        fs::copy(&built_v1, &v1).expect("copy v1 cdylib to per-process directory");
        fs::copy(&built_v2, &v2).expect("copy v2 cdylib to per-process directory");

        BuiltBundles { v1, v2 }
    })
}

fn open_v1() -> GrammarBundle {
    let path = &built_bundles().v1;
    // SAFETY: `built_bundles` compiles the trusted workspace bundle cdylib.
    unsafe { GrammarBundle::open(path) }
        .unwrap_or_else(|err| panic!("failed to open {}: {err}", path.display()))
}

fn open_v2() -> GrammarBundle {
    let path = &built_bundles().v2;
    // SAFETY: `built_bundles` compiles the trusted workspace bundle-v2 cdylib.
    unsafe { GrammarBundle::open(path) }
        .unwrap_or_else(|err| panic!("failed to open {}: {err}", path.display()))
}

#[derive(Debug, PartialEq, Eq)]
struct InspectedNode {
    kind: String,
    source_text: String,
    labels: Vec<(String, String)>,
    children: Vec<InspectedNode>,
}

fn inspect_tree(tree: Tree<'_>) -> InspectedNode {
    match tree.classify() {
        NodeView::Rule(rule) => {
            let mut kind = rule.rule_name().to_owned();
            if let Some(alt) = rule.alt_label() {
                kind.push('#');
                kind.push_str(alt);
            }
            let labels = rule
                .labels()
                .map(|(info, value)| {
                    let rendered = match value {
                        LabelValue::Token(Some(tok)) => {
                            format!("tok({}:{})", tok.token_name().unwrap_or("?"), tok.text())
                        }
                        LabelValue::Token(None) => "tok(None)".to_owned(),
                        LabelValue::TokenList(list) => format!("toks({})", list.len()),
                        LabelValue::Rule(Some(node)) => {
                            format!(
                                "rule({}:{})",
                                node.rule_name().unwrap_or("?"),
                                node.source_text()
                            )
                        }
                        LabelValue::Rule(None) => "rule(None)".to_owned(),
                        LabelValue::RuleList(list) => format!("rules({})", list.len()),
                    };
                    (info.name().to_owned(), rendered)
                })
                .collect();
            let children = rule.children().map(inspect_tree).collect();
            InspectedNode {
                kind,
                source_text: rule.source_text().to_owned(),
                labels,
                children,
            }
        }
        NodeView::Terminal(term) => {
            let sym = term.symbol();
            InspectedNode {
                kind: format!(
                    "T({}:{})",
                    sym.token_name().unwrap_or("?"),
                    sym.token_type()
                ),
                source_text: sym.text().to_owned(),
                labels: Vec::new(),
                children: Vec::new(),
            }
        }
        NodeView::Error(err) => InspectedNode {
            kind: "ERROR".to_owned(),
            source_text: err.get_text(),
            labels: Vec::new(),
            children: Vec::new(),
        },
    }
}

fn collect_rule_tags(node: &InspectedNode, out: &mut Vec<String>) {
    if !node.kind.starts_with("T(") && node.kind != "ERROR" {
        out.push(node.kind.clone());
    }
    for child in &node.children {
        collect_rule_tags(child, out);
    }
}

#[test]
fn dlopen_typed_and_dynamic_all_v1_grammars() {
    let _guard = ARENA_LIMIT_LOCK.read().expect("read lock");
    let bundle = open_v1();

    let csv_client = csv_parser::CSVParserClient::bind(&bundle).expect("bind CSV parser");
    let csv_lex = csv_lexer::CSVLexerClient::bind(&bundle).expect("bind CSV lexer");
    let csv_session = csv_client
        .csvFile("a,b\n1,2\n3,4\n")
        .expect("parse CSV over dlopen");
    assert_eq!(
        csv_session.root().hdr().expect("hdr").source_text(),
        "a,b\n"
    );
    let rows: Vec<Vec<&str>> = csv_session
        .root()
        .row_iter()
        .map(|row| row.field_iter().map(|f| f.source_text()).collect())
        .collect();
    assert_eq!(rows, vec![vec!["1", "2"], vec!["3", "4"]]);
    let csv_tokens = csv_lex.lex("x,y\n").expect("lex CSV over dlopen");
    assert_eq!(
        csv_tokens
            .tokens()
            .iter()
            .map(|t| t.token_type())
            .collect::<Vec<_>>(),
        vec![csv_lexer::TEXT, 1, csv_lexer::TEXT, 3, csv_lexer::EOF,]
    );

    let labels_client = labels_parser::LabelsParserClient::bind(&bundle).expect("bind Labels");
    let labels_session = labels_client
        .s("{ 1 + a * (2++) }")
        .expect("parse Labels over dlopen");
    let inner_e = labels_session
        .root()
        .blk()
        .expect("blk")
        .s()
        .expect("inner s")
        .q()
        .expect("q=e");
    match inner_e {
        labels_parser::EContext::Add(add) => {
            assert_eq!(add.a().expect("a").source_text(), "1");
            assert_eq!(add.b().expect("b").source_text(), "a * (2++)");
        }
        other => panic!("expected Add, got {other:?}"),
    }

    let kw_client =
        keywords_parser::KeywordsParserClient::bind(&bundle).expect("bind Keywords parser");
    let kw_lex = keywords_lexer::KeywordsLexerClient::bind(&bundle).expect("bind Keywords lexer");
    let kw_session = kw_client
        .class("class foo")
        .expect("parse Keywords over dlopen");
    assert_eq!(kw_session.root().ID(0).expect("ID").text(), "foo");
    let kw_tokens = kw_lex
        .lex_mode(keywords_lexer::QUOTED, "bar\\\"baz\"")
        .expect("lex Keywords QUOTED mode over dlopen");
    assert_eq!(kw_tokens.tokens().at(0).token_type(), keywords_lexer::TEXT);
    assert_eq!(kw_tokens.tokens().at(0).text(), "bar");
    assert_eq!(
        kw_tokens.tokens().at(1).token_type(),
        keywords_lexer::ESCAPE
    );
    assert_eq!(kw_tokens.tokens().at(1).text(), "\"");

    let lk_client =
        labelkinds_parser::LabelKindsParserClient::bind(&bundle).expect("bind LabelKinds parser");
    let lk_lex =
        labelkinds_lexer::LabelKindsLexerClient::bind(&bundle).expect("bind LabelKinds lexer");
    let lk_session = lk_client
        .file("x = 1; a, b : int;")
        .expect("parse LabelKinds over dlopen");
    let items = lk_session.root().items().iter().collect::<Vec<_>>();
    assert_eq!(items.len(), 2);
    match items[0] {
        labelkinds_parser::ItemContext::Assign(assign) => {
            assert_eq!(assign.key().expect("key").text(), "x");
            assert_eq!(assign.value().expect("value").source_text(), "1");
        }
        other => panic!("expected Assign, got {other:?}"),
    }
    match items[1] {
        labelkinds_parser::ItemContext::Declare(decl) => {
            let names: Vec<&str> = decl.names().iter().map(|t| t.text()).collect();
            assert_eq!(names, vec!["a", "b"]);
            assert_eq!(decl.type_().expect("type_").source_text(), "int");
        }
        other => panic!("expected Declare, got {other:?}"),
    }
    assert!(lk_lex.lex("x = 1;").expect("lex LabelKinds").tokens().len() >= 4);
}

#[test]
fn grammar_agnostic_host_simultaneous_v1_and_v2_cdylibs() {
    let _guard = ARENA_LIMIT_LOCK.read().expect("read lock");
    let v1_bundle = open_v1();
    let v2_bundle = open_v2();
    assert_ne!(v1_bundle, v2_bundle);

    let v1_grammar = v1_bundle.grammar("labels").expect("v1 labels");
    let v2_grammar = v2_bundle.grammar("labels").expect("v2 labels");

    let v1_rules: Vec<&str> = v1_grammar.rules().iter().map(|r| r.name()).collect();
    let v2_rules: Vec<&str> = v2_grammar.rules().iter().map(|r| r.name()).collect();
    assert_eq!(v1_rules, vec!["s", "e", "blk"]);
    assert_eq!(v2_rules, vec!["s", "e", "atom", "blk"]);
    assert_ne!(
        v1_grammar.token_type_by_name("INT"),
        v2_grammar.token_type_by_name("INT")
    );
    assert_ne!(
        v1_grammar.token_type_by_name("ID"),
        v2_grammar.token_type_by_name("ID")
    );

    let input = "{ 1 + a * (2++) }";
    let v1_session = v1_grammar.parse_by_name("s", input).expect("v1 parse");
    let v2_session = v2_grammar.parse_by_name("s", input).expect("v2 parse");

    assert_eq!(v1_session.root().get_text(), "{1+a*(2++)}");
    assert_eq!(v2_session.root().get_text(), "{1+a*(2++)}");

    let v1_tree = inspect_tree(v1_session.root());
    let v2_tree = inspect_tree(v2_session.root());
    assert_ne!(v1_tree, v2_tree);

    let mut v1_tags = Vec::new();
    let mut v2_tags = Vec::new();
    collect_rule_tags(&v1_tree, &mut v1_tags);
    collect_rule_tags(&v2_tree, &mut v2_tags);

    assert_eq!(
        v1_tags,
        vec![
            "s", "blk", "s", "e#add", "e#anInt", "e#mult", "e#anID", "e#parens", "e#inc",
            "e#anInt",
        ]
    );
    assert_eq!(
        v2_tags,
        vec![
            "s",
            "blk",
            "s",
            "e#prod",
            "e#sum",
            "e#leaf",
            "atom#num",
            "e#leaf",
            "atom#ident",
            "e#leaf",
            "atom#group",
            "e#leaf",
            "atom#bump",
            "atom#num",
        ]
    );

    let v1_top_e = &v1_tree.children[1].children[0].children[0];
    let v2_top_e = &v2_tree.children[1].children[0].children[0];
    assert_eq!(v1_top_e.kind, "e#add");
    assert_eq!(
        v1_top_e.labels,
        vec![
            ("a".to_owned(), "rule(e:1)".to_owned()),
            ("b".to_owned(), "rule(e:a * (2++))".to_owned()),
        ]
    );
    assert_eq!(v2_top_e.kind, "e#prod");
    assert_eq!(
        v2_top_e.labels,
        vec![
            ("lhs".to_owned(), "rule(e:1 + a)".to_owned()),
            ("op".to_owned(), "tok('*':*)".to_owned()),
            ("rhs".to_owned(), "rule(e:(2++))".to_owned()),
        ]
    );

    let v1_lex = v1_grammar.lex(input).expect("v1 lex");
    let v2_lex = v2_grammar.lex(input).expect("v2 lex");
    let v1_texts: Vec<&str> = v1_lex.tokens().iter().map(|t| t.text()).collect();
    let v2_texts: Vec<&str> = v2_lex.tokens().iter().map(|t| t.text()).collect();
    assert_eq!(v1_texts, v2_texts);
    let v1_types: Vec<i32> = v1_lex.tokens().iter().map(|t| t.token_type()).collect();
    let v2_types: Vec<i32> = v2_lex.tokens().iter().map(|t| t.token_type()).collect();
    assert_ne!(v1_types, v2_types);
}

#[test]
fn typed_host_rejects_mismatching_v2_and_subtle_drift_cdylibs() {
    let _guard = ARENA_LIMIT_LOCK.read().expect("read lock");
    let v1_bundle = open_v1();
    let v2_bundle = open_v2();

    assert!(labels_parser::LabelsParserClient::bind(&v1_bundle).is_ok());
    assert!(labels_lexer::LabelsLexerClient::bind(&v1_bundle).is_ok());

    let rule_err = labels_parser::LabelsParserClient::bind(&v2_bundle)
        .expect_err("v1 parser client must reject v2 labels cdylib");
    assert!(matches!(rule_err, BindError::RuleNamesMismatch { .. }));

    let lex_err = labels_lexer::LabelsLexerClient::bind(&v2_bundle)
        .expect_err("v1 lexer client must reject v2 labels cdylib");
    assert!(matches!(lex_err, BindError::SymbolicNamesMismatch { .. }));

    let alt_err = labels_parser::LabelsParserClient::bind_as(&v2_bundle, "labels_alt_drift")
        .expect_err("v1 parser client must reject subtle # alt label drift across cdylib");
    assert!(matches!(alt_err, BindError::AltLabelsMismatch { .. }));

    let elem_err = labels_parser::LabelsParserClient::bind_as(&v2_bundle, "labels_elem_drift")
        .expect_err("v1 parser client must reject subtle element label drift across cdylib");
    assert!(matches!(elem_err, BindError::LabelsMismatch { .. }));
}

#[test]
fn keepalive_keeps_cdylib_mapped_until_last_session_drops_across_threads() {
    let _guard = ARENA_LIMIT_LOCK.read().expect("read lock");
    let bundle = open_v1();
    let csv_client = csv_parser::CSVParserClient::bind(&bundle).expect("bind CSV");
    let csv_grammar = bundle.grammar("csv").expect("csv grammar");

    let parse_session = csv_client
        .csvFile_owned(b"h1,h2\nv1,v2\n".as_slice())
        .expect("owned typed parse");
    let lex_session = csv_grammar
        .lex_owned(0, b"h1,h2\n".as_slice())
        .expect("owned lex");

    drop(csv_client);
    drop(csv_grammar);
    drop(bundle);

    let handle = thread::spawn(move || {
        let root = parse_session.root();
        let hdr = root.hdr().expect("hdr").source_text().to_owned();
        let sexp = root.to_string_tree();
        let first_field = root.row(0).expect("row 0").field(0).expect("field 0");
        let loc = first_field.start_token().expect("start").location();
        let tok_count = lex_session.tokens().len();
        let first_tok_text = lex_session.tokens().at(0).text().to_owned();
        drop(parse_session);
        drop(lex_session);
        (hdr, sexp, loc, tok_count, first_tok_text)
    });

    let (hdr, sexp, loc, tok_count, first_tok_text) = handle.join().expect("worker thread");
    assert_eq!(hdr, "h1,h2\n");
    assert!(sexp.contains("(csvFile"));
    assert_eq!(loc, (2, 0));
    assert_eq!(tok_count, 5);
    assert_eq!(first_tok_text, "h1");
}

#[test]
fn abi_version_mismatch_and_missing_library_errors() {
    let bad_abi_path = Path::new(env!("BAD_ABI_CDYLIB"));
    assert!(
        bad_abi_path.is_file(),
        "bad_abi_mock cdylib missing at {}",
        bad_abi_path.display()
    );

    // SAFETY: `bad_abi_mock` only defines `antlr_abi_version() -> 999`.
    let err = unsafe { GrammarBundle::open(bad_abi_path) }
        .expect_err("open must fail with AbiMismatch before resolving remaining symbols");
    assert!(matches!(
        err,
        LoadError::AbiMismatch {
            expected: ANTLR_ABI_VERSION,
            actual: 999
        }
    ));

    let missing = bad_abi_path.with_file_name("definitely_missing_antlr_bundle_library.so");
    // SAFETY: Opening a nonexistent library path returns `LoadError::Open`.
    let open_err =
        unsafe { GrammarBundle::open(&missing) }.expect_err("nonexistent cdylib must fail");
    assert!(matches!(open_err, LoadError::Open { .. }));
}

#[test]
fn panic_catching_and_arena_limit_isolation_across_cdylibs() {
    let _guard = ARENA_LIMIT_LOCK.write().expect("write lock");
    let v1_bundle = open_v1();
    let v2_bundle = open_v2();

    let kw_client =
        keywords_parser::KeywordsParserClient::bind(&v1_bundle).expect("bind Keywords parser");
    let kw_lex =
        keywords_lexer::KeywordsLexerClient::bind(&v1_bundle).expect("bind Keywords lexer");

    let parse_panic = kw_client
        .from("boom")
        .expect_err("parser panic action must surface as ParseError::Fatal across cdylib");
    match parse_panic {
        ParseError::Fatal { message, .. } => {
            assert!(
                message.contains("the parser panicked: boom"),
                "unexpected message: {message}"
            );
        }
        other => panic!("expected Fatal, got {other:?}"),
    }
    assert!(kw_client.class("class ok").is_ok());

    let lex_panic = kw_lex
        .lex("!")
        .expect_err("lexer panic action must surface as ParseError::Fatal across cdylib");
    match lex_panic {
        ParseError::Fatal { message, .. } => {
            assert!(
                message.contains("the lexer panicked: crash"),
                "unexpected message: {message}"
            );
        }
        other => panic!("expected Fatal, got {other:?}"),
    }
    assert!(kw_lex.lex("ok").is_ok());

    let csv_client = csv_parser::CSVParserClient::bind(&v1_bundle).expect("bind CSV");
    let v2_labels = v2_bundle.grammar("labels").expect("v2 labels");
    let large_csv: String = (0..100).map(|i| format!("a{i},b{i}\n")).collect();

    assert!(
        v1_bundle.set_arena_allocation_limit(1024),
        "v1 cdylib was built with arena-allocation-limit enabled"
    );

    let limit_err = csv_client
        .csvFile(&large_csv)
        .expect_err("100-row CSV parse must hit v1 arena limit");
    match limit_err {
        ParseError::Fatal { message, .. } => {
            assert!(message.contains("limit"), "unexpected message: {message}");
        }
        other => panic!("expected Fatal arena limit error, got {other:?}"),
    }

    assert!(
        v1_bundle
            .grammar("csv")
            .expect("csv")
            .lex(&large_csv)
            .is_ok(),
        "lexing is not subject to the parse arena limit"
    );

    let large_v2_expr = format!("{{{}}}", vec!["1 + a * (2++)"; 60].join(" + "));
    assert!(
        v2_labels.parse_by_name("s", &large_v2_expr).is_ok(),
        "v2 cdylib has isolated static state and must not be affected by v1 arena limit"
    );

    assert!(v1_bundle.set_arena_allocation_limit(0));
    let ok_session = csv_client
        .csvFile(&large_csv)
        .expect("clearing arena limit restores CSV parsing");
    assert_eq!(ok_session.root().row_iter().count(), 99);
}
