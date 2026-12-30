// SPDX-License-Identifier: BSD-3-Clause
// Copyright (c) 2026 Bo Lin
//! Integration tests for generated typed Rust FFI clients (`--ffi-client`).

extern crate dbt_antlr_ffi_test_bundle;

use std::collections::HashSet;
use std::error::Error as _;
use std::thread;

use dbt_antlr_runtime::ffi::client::{
    BindError, ExpectedGrammar, ExpectedLabel, ExpectedLexer, ExpectedRule, GrammarBundle,
    GrammarError, LabelKind, NodeConversionError, NodeKind, ParseError, TypedNode as _,
};

#[rustfmt::skip]
#[path = "../src/clients"]
mod clients {
    pub mod csvlexer_client;
    pub mod csvparser_client;
    pub mod keywordslexer_client;
    pub mod keywordsparser_client;
    pub mod labelkindslexer_client;
    pub mod labelkindsparser_client;
    pub mod labelslexer_client;
    pub mod labelsparser_client;
}

use clients::{
    csvlexer_client as csv_lexer, csvparser_client as csv_parser,
    keywordslexer_client as keywords_lexer, keywordsparser_client as keywords_parser,
    labelkindslexer_client as labelkinds_lexer, labelkindsparser_client as labelkinds_parser,
    labelslexer_client as labels_lexer, labelsparser_client as labels_parser,
};

fn bundle() -> GrammarBundle {
    // SAFETY: `dbt-antlr-ffi-test-bundle` exports the linked `antlr_*` symbols.
    unsafe { GrammarBundle::from_linked() }.expect("linked bundle loads")
}

#[test]
fn typed_csv_contexts_accessors_and_sessions() {
    let b = bundle();
    let client = csv_parser::CSVParserClient::bind(&b).expect("csv client binds");
    assert_eq!(client.grammar().name(), csv_parser::BUNDLE_NAME);
    assert_eq!(
        csv_parser::CSVParserClient::bind_as(&b, "csv").expect("bind_as"),
        client
    );

    let session = client
        .csvFile("name,age\n\"ada\",36\n,0\n")
        .expect("strict parse");
    assert!(!session.has_errors());
    assert!(session.syntax_errors().is_empty());
    assert_eq!(session.input(), "name,age\n\"ada\",36\n,0\n");
    assert_eq!(session.grammar(), client.grammar());
    assert!(format!("{session:?}").contains("TypedParseSession"));

    let root = session.root();
    assert_eq!(root.rule_name(), Some("csvFile"));
    assert_eq!(root.as_tree(), session.session().root());
    assert_eq!(
        csv_parser::CsvFileContext::RULE_INDEX,
        csv_parser::RULE_csvFile
    );

    let hdr = root.hdr().expect("hdr");
    let hdr_row = hdr.row().expect("hdr row");
    let hdr_fields: Vec<&str> = hdr_row
        .field_iter()
        .map(|f| f.TEXT().expect("TEXT").text())
        .collect();
    assert_eq!(hdr_fields, ["name", "age"]);
    assert!(hdr_row.field(0).unwrap().STRING().is_none());
    assert_eq!(hdr_row.field(1).unwrap().TEXT().unwrap().text(), "age");
    assert!(hdr_row.field(2).is_none());
    assert_eq!(hdr_row.field_all().len(), 2);

    let rows = root.row_all();
    assert_eq!(rows.len(), 2);
    assert_eq!(root.row(0), Some(rows[0]));
    assert_eq!(root.row(1), Some(rows[1]));
    assert_eq!(root.row(2), None);
    assert_eq!(
        rows[0].field(0).unwrap().STRING().unwrap().text(),
        "\"ada\""
    );
    assert!(rows[0].field(0).unwrap().TEXT().is_none());
    assert_eq!(rows[0].field(1).unwrap().TEXT().unwrap().text(), "36");
    assert!(rows[1].field(0).unwrap().TEXT().is_none());
    assert!(rows[1].field(0).unwrap().STRING().is_none());

    let mut set = HashSet::new();
    set.insert(rows[0]);
    set.insert(rows[1]);
    assert_eq!(set.len(), 2);
    assert!(set.contains(&root.row(0).unwrap()));

    let bytes_session = client.csvFile_bytes(b"a,b\n1,2\n").expect("bytes parse");
    assert_eq!(bytes_session.root().row_iter().count(), 1);

    let owned_session = client
        .csvFile_owned(b"x,y\n3,4\n".to_vec())
        .expect("owned parse");
    let moved_text = thread::spawn(move || {
        let root = owned_session.root();
        let row0 = root.row(0).unwrap();
        let f0 = row0.field(0).unwrap().TEXT().unwrap().text().to_owned();
        let untyped = owned_session.into_session();
        (f0, untyped.root().source_text().to_owned())
    })
    .join()
    .expect("thread succeeded");
    assert_eq!(moved_text, ("3".to_owned(), "x,y\n3,4\n".to_owned()));

    let owned_from_box_str = client
        .csvFile_owned(Box::<str>::from("m,n\n5,6\n"))
        .expect("owned parse accepts Box<str> via Into<Box<[u8]>>");
    assert_eq!(owned_from_box_str.root().row_iter().count(), 1);
    let owned_from_slice = client
        .csvFile_owned(b"m,n\n5,6\n".as_slice())
        .expect("owned parse accepts &[u8] via Into<Box<[u8]>>");
    assert_eq!(owned_from_slice.root().row_iter().count(), 1);

    let lex_client = csv_lexer::CSVLexerClient::bind(&b).expect("csv lexer binds");
    let lex_session = lex_client.lex("a,b\n").expect("csv lex");
    assert_eq!(lex_session.tokens().at(0).token_type(), csv_lexer::TEXT);
    assert_eq!(
        lex_session.tokens().at(0).channel(),
        csv_lexer::DEFAULT_TOKEN_CHANNEL
    );
}

#[test]
fn typed_labels_enum_pattern_matching_and_error_fallback() {
    use labels_parser::{EContext, LabelsParserClient};

    fn eval_expr(expr: EContext<'_>) -> i64 {
        match expr {
            EContext::Add(add) => {
                let left = add.e(0).expect("lhs");
                let right = add.e(1).expect("rhs");
                assert_eq!(add.e(2), None);
                assert_eq!(add.e_all(), vec![left, right]);
                eval_expr(left) + eval_expr(right)
            }
            EContext::Mult(mult) => {
                let parts = mult.e_all();
                assert_eq!(parts.len(), 2);
                eval_expr(parts[0]) * eval_expr(parts[1])
            }
            EContext::Parens(parens) => eval_expr(parens.e().expect("inner")),
            EContext::Inc(inc) => eval_expr(inc.e().expect("inner")) + 1,
            EContext::Dec(dec) => eval_expr(dec.e().expect("inner")) - 1,
            EContext::AnInt(int_ctx) => int_ctx.INT().expect("INT").text().parse().unwrap(),
            EContext::AnID(id_ctx) => match id_ctx.ID().expect("ID").text() {
                "a" => 10,
                "b" => 4,
                other => panic!("unexpected identifier {other}"),
            },
            EContext::Error(err) => panic!("unexpected error node: {err:?}"),
        }
    }

    let b = bundle();
    let client = LabelsParserClient::bind(&b).expect("labels client binds");

    let stmt_session = client.s("{ (a + 2) * (b++) }").expect("parse s");
    let stmt = stmt_session.root();
    assert!(stmt.e().is_none());
    let blk = stmt.blk().expect("blk");
    let inner = blk.s().expect("inner s");
    assert!(inner.blk().is_none());
    let expr = inner.e().expect("expr");
    assert_eq!(eval_expr(expr), (10 + 2) * (4 + 1));

    let dec_session = client.e("10--").expect("parse e");
    let dec_root = dec_session.root();
    assert!(matches!(dec_root, EContext::Dec(_)));
    assert_eq!(eval_expr(dec_root), 9);
    if let EContext::Dec(dec) = dec_root {
        let upcast: EContext<'_> = dec.into();
        assert_eq!(upcast, dec_root);
    }

    let rec = client
        .s_recovering("{ ( a + 1 }")
        .expect("recovering parse");
    assert!(rec.has_errors());
    let parens = rec.root().blk().unwrap().s().unwrap().e().unwrap();
    let EContext::Parens(parens_ctx) = parens else {
        panic!("expected Parens, got {parens:?}");
    };
    let missing = parens_ctx
        .child(parens_ctx.len() - 1)
        .expect("missing leaf");
    assert_eq!(missing.kind(), NodeKind::Error);
    assert_eq!(missing.symbol().unwrap().text(), "<missing ')'>");

    let empty_e = client.e_recovering("").expect("recovering empty e");
    assert!(empty_e.has_errors());
    assert!(matches!(empty_e.root(), EContext::Error(_)));
    if let EContext::Error(err_ctx) = empty_e.root() {
        assert_eq!(err_ctx.alt_label_index(), None);
        let roundtrip = labels_parser::EErrorContext::try_from(err_ctx.as_tree())
            .expect("EErrorContext TryFrom");
        assert_eq!(roundtrip, err_ctx);
        let upcast: EContext<'_> = err_ctx.into();
        assert_eq!(upcast, empty_e.root());
    }

    let _labels_lex = labels_lexer::LabelsLexerClient::bind(&b).expect("labels lexer binds");
}

#[test]
fn typed_keywords_split_grammar_lexer_modes_and_panics() {
    let b = bundle();
    let parser = keywords_parser::KeywordsParserClient::bind(&b).expect("keywords parser binds");
    let lexer = keywords_lexer::KeywordsLexerClient::bind(&b).expect("keywords lexer binds");

    let session = parser
        .from("class alpha beta gamma lambda z")
        .expect("parse from");
    let root = session.root();
    assert_eq!(root.EOF().expect("EOF").token_type(), keywords_parser::EOF);
    let stmts = root.statement_all();
    assert_eq!(stmts.len(), 2);
    assert_eq!(root.statement(0), Some(stmts[0]));

    let cls = stmts[0].class().expect("class");
    assert_eq!(cls.CLASS().unwrap().text(), "class");
    let ids: Vec<&str> = cls.ID_iter().map(|t| t.text()).collect();
    assert_eq!(ids, ["alpha", "beta", "gamma"]);
    assert_eq!(cls.ID(1).unwrap().text(), "beta");
    assert_eq!(cls.ID(3), None);
    assert_eq!(cls.ID_all().len(), 3);

    let lam = stmts[1].lambda().expect("lambda");
    assert_eq!(lam.LAMBDA().unwrap().text(), "lambda");
    let nested = lam.nested().expect("nested");
    assert_eq!(nested.ID().unwrap().text(), "z");

    let boom_err = parser.boom("boom").expect_err("panicking parser action");
    assert!(
        matches!(&boom_err, ParseError::Fatal { message, .. } if message.contains("the parser panicked: boom")),
        "{boom_err:?}"
    );

    let lex_default = lexer.lex("class a // c\n#dir").expect("default mode lex");
    let channels: Vec<(i32, i32)> = lex_default
        .tokens()
        .iter()
        .map(|t| (t.token_type(), t.channel()))
        .collect();
    assert_eq!(
        channels,
        [
            (keywords_lexer::CLASS, keywords_lexer::DEFAULT_TOKEN_CHANNEL),
            (keywords_lexer::ID, keywords_lexer::DEFAULT_TOKEN_CHANNEL),
            (keywords_lexer::COMMENT, keywords_lexer::HIDDEN),
            (keywords_lexer::DIRECTIVE, keywords_lexer::DIRECTIVES),
            (keywords_lexer::EOF, keywords_lexer::DEFAULT_TOKEN_CHANNEL),
        ]
    );

    let lex_quoted = lexer
        .lex_mode(keywords_lexer::QUOTED, "hello\\n")
        .expect("quoted mode lex");
    let quoted_types: Vec<i32> = lex_quoted.tokens().iter().map(|t| t.token_type()).collect();
    assert_eq!(
        quoted_types,
        [
            keywords_lexer::TEXT,
            keywords_lexer::ESCAPE,
            keywords_lexer::EOF,
        ]
    );
    assert_eq!(lex_quoted.tokens().at(1).text(), "n");

    let lex_push_pop = lexer.lex("\"hello\"class").expect("push/pop mode lex");
    let push_pop_types: Vec<i32> = lex_push_pop
        .tokens()
        .iter()
        .map(|t| t.token_type())
        .collect();
    assert_eq!(
        push_pop_types,
        [
            keywords_lexer::OPEN,
            keywords_lexer::TEXT,
            keywords_lexer::CLOSE,
            keywords_lexer::CLASS,
            keywords_lexer::EOF,
        ]
    );

    let lex_rec = lexer
        .lex_recovering(keywords_lexer::DEFAULT_MODE, "class 1")
        .expect("recovering lex");
    assert!(lex_rec.has_errors());

    let lex_bytes = lexer
        .lex_bytes(keywords_lexer::DEFAULT_MODE, b"class a")
        .expect("lex bytes");
    assert_eq!(lex_bytes.tokens().len(), 3);

    let lex_owned = lexer
        .lex_owned(keywords_lexer::DEFAULT_MODE, b"lambda x".to_vec())
        .expect("lex owned");
    assert_eq!(
        lex_owned.tokens().at(0).token_type(),
        keywords_lexer::LAMBDA
    );
}

#[test]
fn typed_labelkinds_all_four_label_kinds_and_keyword_escape() {
    use labelkinds_parser::{ItemContext, LabelKindsParserClient};

    let b = bundle();
    let client = LabelKindsParserClient::bind(&b).expect("labelkinds client binds");
    let _lex = labelkinds_lexer::LabelKindsLexerClient::bind(&b).expect("labelkinds lexer binds");

    let input = "\
x = 1 + 2 * 3 ;
a , b , c , d , e : u ;
+ - + 4 ;
! p q r ;
call f ;
opt ;
opt g 5 ;
? ? ;
% m n o ;
";
    let session = client.file(input).expect("parse labelkinds");
    let file = session.root();
    assert_eq!(
        file.end().expect("end EOF").token_type(),
        labelkinds_parser::EOF
    );

    let items: Vec<ItemContext<'_>> = file.items().iter().collect();
    assert_eq!(items.len(), 9);
    assert_eq!(file.items().len(), 9);
    assert_eq!(file.items().get(0), Some(items[0]));
    assert_eq!(file.items().get(9), None);

    let ItemContext::Assign(assign) = items[0] else {
        panic!("expected Assign, got {:?}", items[0]);
    };
    assert_eq!(assign.key().expect("key").text(), "x");
    let expr = assign.value().expect("value");
    let operands: Vec<labelkinds_parser::ExprContext<'_>> = expr.operands().iter().collect();
    assert_eq!(operands.len(), 2);
    assert_eq!(operands[0].source_text(), "1");
    assert_eq!(operands[1].source_text(), "2 * 3");
    assert_eq!(operands[1].op().expect("op").text(), "*");
    assert_eq!(operands[1].left().expect("left").source_text(), "2");
    assert_eq!(operands[1].right().expect("right").source_text(), "3");

    let ItemContext::Declare(declare) = items[1] else {
        panic!("expected Declare, got {:?}", items[1]);
    };
    let names: Vec<&str> = declare.names().iter().map(|t| t.text()).collect();
    assert_eq!(names, ["a", "b", "c", "d", "e"]);
    assert_eq!(declare.type_().expect("type_").source_text(), "u");

    let ItemContext::Signed(signed) = items[2] else {
        panic!("expected Signed, got {:?}", items[2]);
    };
    assert_eq!(signed.sign().expect("sign").text(), "+");
    let signs: Vec<&str> = signed.signs().iter().map(|t| t.text()).collect();
    assert_eq!(signs, ["-", "+"]);
    assert_eq!(signed.start().expect("start").source_text(), "4");

    let ItemContext::Negated(negated) = items[3] else {
        panic!("expected Negated, got {:?}", items[3]);
    };
    assert_eq!(negated.not().expect("not").text(), "p");
    let rest: Vec<&str> = negated.rest().iter().map(|t| t.text()).collect();
    assert_eq!(rest, ["q", "r"]);

    let ItemContext::Invoke(invoke) = items[4] else {
        panic!("expected Invoke, got {:?}", items[4]);
    };
    let call = invoke.callee().expect("callee");
    assert_eq!(call.name().expect("callee name").text(), "f");

    let ItemContext::Optional(empty_opt) = items[5] else {
        panic!("expected Optional, got {:?}", items[5]);
    };
    assert!(empty_opt.first().is_none());
    assert!(empty_opt.second().is_none());

    let ItemContext::Optional(full_opt) = items[6] else {
        panic!("expected Optional, got {:?}", items[6]);
    };
    assert_eq!(full_opt.first().expect("first").text(), "g");
    assert_eq!(full_opt.second().expect("second").text(), "5");

    let ItemContext::Marked(marked) = items[7] else {
        panic!("expected Marked, got {:?}", items[7]);
    };
    let marks: Vec<&str> = marked.marks().iter().map(|t| t.text()).collect();
    assert_eq!(marks, ["?", "?"]);

    let ItemContext::Wildcard(wildcard) = items[8] else {
        panic!("expected Wildcard, got {:?}", items[8]);
    };
    let wild = wildcard.wild().expect("wild");
    assert_eq!(wild.head().expect("head").text(), "m");
    let tail: Vec<&str> = wild.tail().iter().map(|t| t.text()).collect();
    assert_eq!(tail, ["n", "o"]);

    let rec = client
        .file_recovering("= ;")
        .expect("recovering labelkinds");
    assert!(rec.has_errors());
    let first_item = rec.root().items().get(0).expect("recovered item");
    assert!(matches!(first_item, ItemContext::Error(_)));
}

#[test]
fn try_from_tree_validates_kind_grammar_rule_and_alternative() {
    let b = bundle();
    let csv = csv_parser::CSVParserClient::bind(&b).unwrap();
    let labels = labels_parser::LabelsParserClient::bind(&b).unwrap();

    let csv_session = csv.csvFile("a,b\n1,2\n").unwrap();
    let csv_root_tree = csv_session.root().as_tree();
    let csv_leaf_tree = csv_session
        .root()
        .hdr()
        .unwrap()
        .row()
        .unwrap()
        .field(0)
        .unwrap()
        .child(0)
        .unwrap();

    assert_eq!(
        csv_parser::CsvFileContext::try_from(csv_root_tree),
        Ok(csv_session.root())
    );
    let not_rule = csv_parser::CsvFileContext::try_from(csv_leaf_tree).expect_err("leaf fails");
    assert_eq!(
        not_rule,
        NodeConversionError::NotARule {
            actual: NodeKind::Terminal,
        }
    );
    assert!(not_rule.source().is_none());
    assert!(not_rule.to_string().contains("Terminal"));

    let wrong_rule = csv_parser::RowContext::try_from(csv_root_tree).expect_err("wrong rule");
    assert_eq!(
        wrong_rule,
        NodeConversionError::WrongRule {
            expected: csv_parser::RULE_row,
            actual: csv_parser::RULE_csvFile,
            actual_name: Some("csvFile".to_owned()),
        }
    );
    assert!(wrong_rule.to_string().contains("csvFile"));

    let wrong_grammar =
        labels_parser::SContext::try_from(csv_root_tree).expect_err("wrong grammar");
    assert!(matches!(
        wrong_grammar,
        NodeConversionError::WrongGrammar(_)
    ));
    assert!(wrong_grammar.source().is_some());
    assert!(wrong_grammar.to_string().contains("different grammar"));

    let labels_session = labels.e("1 + 2").unwrap();
    let e_tree = labels_session.root().as_tree();
    let add = labels_parser::AddContext::try_from(e_tree).expect("AddContext matches");
    assert_eq!(add.as_tree(), e_tree);
    assert_eq!(labels_parser::AddContext::RULE_INDEX, labels_parser::RULE_e);
    assert_eq!(labels_parser::AddContext::ALT_INDEX, 0);
    assert_eq!(
        labels_parser::EErrorContext::RULE_INDEX,
        labels_parser::RULE_e
    );
    let wrong_alt = labels_parser::MultContext::try_from(e_tree).expect_err("Mult != Add");
    assert_eq!(
        wrong_alt,
        NodeConversionError::WrongAlternative {
            rule_index: labels_parser::RULE_e,
            expected_alt: Some(2),
            actual_alt: Some(0),
        }
    );
    assert!(wrong_alt.to_string().contains("alternative"));
}

#[test]
fn bind_error_detects_every_schema_drift() {
    let b = bundle();

    let missing =
        csv_parser::CSVParserClient::bind_as(&b, "does_not_exist").expect_err("unknown grammar");
    assert!(matches!(
        &missing,
        BindError::Grammar(GrammarError::NotFound { name }) if name == "does_not_exist"
    ));
    assert!(missing.source().is_some());

    let wrong = csv_parser::CSVParserClient::bind_as(&b, "labels").expect_err("labels != csv");
    assert!(matches!(wrong, BindError::RuleNamesMismatch { .. }));
    assert!(wrong.source().is_none());
    assert!(wrong.to_string().contains("rule names"));

    let wrong_lexer = csv_lexer::CSVLexerClient::bind_as(&b, "keywords")
        .expect_err("keywords lexer != csv lexer");
    assert!(matches!(
        wrong_lexer,
        BindError::SymbolicNamesMismatch { .. }
    ));

    let kw = b.grammar("keywords").unwrap();
    let drifted_entry = ExpectedGrammar {
        rules: &[
            ExpectedRule {
                name: "from",
                is_entry: true,
                alt_labels: &[],
                label_tables: &[&[]],
            },
            ExpectedRule {
                name: "statement",
                is_entry: true,
                alt_labels: &[],
                label_tables: &[&[]],
            },
            ExpectedRule {
                name: "class",
                is_entry: true,
                alt_labels: &[],
                label_tables: &[&[]],
            },
            ExpectedRule {
                name: "lambda",
                is_entry: true,
                alt_labels: &[],
                label_tables: &[&[]],
            },
            ExpectedRule {
                name: "nested",
                is_entry: true,
                alt_labels: &[],
                label_tables: &[&[]],
            },
            ExpectedRule {
                name: "boom",
                is_entry: true,
                alt_labels: &[],
                label_tables: &[&[]],
            },
        ],
        symbolic_names: kw.symbolic_names(),
        literal_names: kw.literal_names(),
    };
    let entry_err = kw
        .validate_expected(&drifted_entry)
        .expect_err("entry mismatch");
    assert_eq!(
        entry_err,
        BindError::EntryRulesMismatch {
            grammar: "keywords".to_owned(),
            rule_index: 4,
            rule_name: "nested".to_owned(),
            expected: true,
            actual: false,
        }
    );
    assert!(entry_err.to_string().contains("entry flag"));

    let labels = b.grammar("labels").unwrap();
    let drifted_alts = ExpectedGrammar {
        rules: &[
            ExpectedRule {
                name: "s",
                is_entry: true,
                alt_labels: &[],
                label_tables: &[&[ExpectedLabel {
                    name: "q",
                    kind: LabelKind::Rule,
                    target_rule: Some(1),
                }]],
            },
            ExpectedRule {
                name: "e",
                is_entry: true,
                alt_labels: &["wrong"],
                label_tables: &[&[], &[]],
            },
            ExpectedRule {
                name: "blk",
                is_entry: true,
                alt_labels: &[],
                label_tables: &[&[]],
            },
        ],
        symbolic_names: labels.symbolic_names(),
        literal_names: labels.literal_names(),
    };
    let alt_err = labels
        .validate_expected(&drifted_alts)
        .expect_err("alt mismatch");
    assert!(matches!(
        &alt_err,
        BindError::AltLabelsMismatch { rule_index: 1, rule_name, .. } if rule_name == "e"
    ));
    assert!(alt_err.to_string().contains("alternative labels"));

    let lk = b.grammar("labelkinds").unwrap();
    let drifted_label = ExpectedGrammar {
        rules: &[
            ExpectedRule {
                name: "file",
                is_entry: true,
                alt_labels: &[],
                label_tables: &[&[
                    ExpectedLabel {
                        name: "items",
                        kind: LabelKind::TokenList,
                        target_rule: None,
                    },
                    ExpectedLabel {
                        name: "end",
                        kind: LabelKind::Token,
                        target_rule: None,
                    },
                ]],
            },
            ExpectedRule {
                name: "item",
                is_entry: true,
                alt_labels: &[],
                label_tables: &[&[]],
            },
            ExpectedRule {
                name: "expr",
                is_entry: true,
                alt_labels: &[],
                label_tables: &[&[]],
            },
            ExpectedRule {
                name: "atom",
                is_entry: true,
                alt_labels: &[],
                label_tables: &[&[]],
            },
            ExpectedRule {
                name: "typeRef",
                is_entry: true,
                alt_labels: &[],
                label_tables: &[&[]],
            },
            ExpectedRule {
                name: "call",
                is_entry: true,
                alt_labels: &[],
                label_tables: &[&[]],
            },
            ExpectedRule {
                name: "property",
                is_entry: true,
                alt_labels: &[],
                label_tables: &[&[]],
            },
            ExpectedRule {
                name: "wildcards",
                is_entry: true,
                alt_labels: &[],
                label_tables: &[&[]],
            },
        ],
        symbolic_names: lk.symbolic_names(),
        literal_names: lk.literal_names(),
    };
    let label_err = lk
        .validate_expected(&drifted_label)
        .expect_err("label mismatch");
    assert!(matches!(
        &label_err,
        BindError::LabelsMismatch { rule_index: 0, rule_name, .. } if rule_name == "file"
    ));
    assert!(label_err.to_string().contains("element labels"));
}

#[test]
fn bind_error_detects_vocabulary_drift() {
    let b = bundle();
    let csv = b.grammar("csv").unwrap();
    let csv_rules = [
        ExpectedRule {
            name: "csvFile",
            is_entry: true,
            alt_labels: &[],
            label_tables: &[&[]],
        },
        ExpectedRule {
            name: "hdr",
            is_entry: true,
            alt_labels: &[],
            label_tables: &[&[]],
        },
        ExpectedRule {
            name: "row",
            is_entry: true,
            alt_labels: &[],
            label_tables: &[&[]],
        },
        ExpectedRule {
            name: "field",
            is_entry: true,
            alt_labels: &[],
            label_tables: &[&[]],
        },
    ];
    let drifted_sym = ExpectedGrammar {
        rules: &csv_rules,
        symbolic_names: &[
            None,
            None,
            None,
            None,
            Some("WS"),
            Some("OTHER"),
            Some("STRING"),
        ],
        literal_names: csv.literal_names(),
    };
    let sym_err = csv
        .validate_expected(&drifted_sym)
        .expect_err("symbolic mismatch");
    assert!(matches!(sym_err, BindError::SymbolicNamesMismatch { .. }));
    assert!(sym_err.to_string().contains("symbolic token names"));

    let drifted_lit = ExpectedGrammar {
        rules: &csv_rules,
        symbolic_names: csv.symbolic_names(),
        literal_names: &[None, Some("';'"), Some("'\\r'"), Some("'\\n'")],
    };
    let lit_err = csv
        .validate_expected(&drifted_lit)
        .expect_err("literal mismatch");
    assert!(matches!(lit_err, BindError::LiteralNamesMismatch { .. }));
    assert!(lit_err.to_string().contains("literal token names"));

    let drifted_lex_lit = ExpectedLexer {
        symbolic_names: csv.symbolic_names(),
        literal_names: &[None, Some("';'")],
    };
    let lex_lit_err = csv
        .validate_expected_lexer(&drifted_lex_lit)
        .expect_err("lexer literal prefix mismatch");
    assert!(matches!(
        lex_lit_err,
        BindError::LiteralNamesMismatch { .. }
    ));

    let empty_literals_lex = ExpectedLexer {
        symbolic_names: csv.symbolic_names(),
        literal_names: &[],
    };
    let empty_lit_err = csv.validate_expected_lexer(&empty_literals_lex).expect_err(
        "empty expected literal_names must fail when bundle has literals in 0..vocab_len",
    );
    assert!(matches!(
        empty_lit_err,
        BindError::LiteralNamesMismatch { .. }
    ));

    let trailing_slot_lit = ExpectedLexer {
        symbolic_names: &[None, None, None, None, Some("WS")],
        literal_names: &[None, Some("','"), Some("'\\r'"), Some("'\\n'"), Some("' '")],
    };
    let trailing_slot_err = csv
        .validate_expected_lexer(&trailing_slot_lit)
        .expect_err("trailing None-trimmed literal slot mismatch must fail");
    assert!(matches!(
        trailing_slot_err,
        BindError::LiteralNamesMismatch { .. }
    ));
}
