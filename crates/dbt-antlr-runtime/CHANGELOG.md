# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.21.0](https://github.com/sdf-labs/dbt-antlr/compare/dbt-antlr-runtime-v0.20.0...dbt-antlr-runtime-v0.21.0) - 2027-01-01

### Added

- *(runtime,codegen)* add safe zero-copy Rust FFI client, dlopen loader, and typed views (--ffi-client) ([#225](https://github.com/sdf-labs/dbt-antlr/pull/225))

### Other

- *(runtime,codegen)* remove FinalizedAtnGraph and consolidate on runtime ATN ([#227](https://github.com/sdf-labs/dbt-antlr/pull/227))

## [0.20.0](https://github.com/sdf-labs/dbt-antlr/compare/dbt-antlr-runtime-v0.19.0...dbt-antlr-runtime-v0.20.0) - 2026-12-21

### Other

- *(runtime,codegen)* [**breaking**] compact static parser DFA rows with per-table token classes ([#223](https://github.com/sdf-labs/dbt-antlr/pull/223))
- *(runtime,codegen)* [**breaking**] make static DFA `from_image` unsafe and validate only the preamble ([#221](https://github.com/sdf-labs/dbt-antlr/pull/221))

## [0.19.0](https://github.com/sdf-labs/dbt-antlr/compare/dbt-antlr-runtime-v0.18.0...dbt-antlr-runtime-v0.19.0) - 2026-12-17

### Other

- *(runtime)* [**breaking**] share parser-generic runtime code with `dyn Parser` ([#216](https://github.com/sdf-labs/dbt-antlr/pull/216))
- *(runtime)* migrate from fxhash to rustc-hash ([#217](https://github.com/sdf-labs/dbt-antlr/pull/217))

## [0.18.0](https://github.com/sdf-labs/dbt-antlr/compare/dbt-antlr-runtime-v0.17.1...dbt-antlr-runtime-v0.18.0) - 2026-12-14

### Added

- *(atn)* [**breaking**] replace PATN v3 and lexer v4 serialization with compact binary ATN format ([#214](https://github.com/sdf-labs/dbt-antlr/pull/214))

### Other

- *(runtime,codegen)* deferred zero-cost error synchronization across all parser modes ([#213](https://github.com/sdf-labs/dbt-antlr/pull/213))
- *(runtime)* replace dyn FnMut with fn pointer and union Call in check_thread_stack! ([#210](https://github.com/sdf-labs/dbt-antlr/pull/210))
- *(runtime)* mark ParserATNSimulator prediction entrypoints #[inline(never)] ([#208](https://github.com/sdf-labs/dbt-antlr/pull/208))

## [0.17.1](https://github.com/sdf-labs/dbt-antlr/compare/dbt-antlr-runtime-v0.17.0...dbt-antlr-runtime-v0.17.1) - 2026-12-11

### Fixed

- *(runtime)* lower THREAD_STACK_MAX_SEGMENTS from 64 to 16 ([#202](https://github.com/sdf-labs/dbt-antlr/pull/202))
- *(runtime)* guard ParserATNSimulator closure recursion with check_thread_stack! ([#200](https://github.com/sdf-labs/dbt-antlr/pull/200))
- *(runtime)* make PredictionContext::from_rule_context_with_neutral iterative ([#198](https://github.com/sdf-labs/dbt-antlr/pull/198))
- *(runtime)* make ParseTree::get_text iterative to prevent stack overflow ([#197](https://github.com/sdf-labs/dbt-antlr/pull/197))

### Other

- *(runtime)* skip the redundant bounds check in CommonToken::get_text ([#207](https://github.com/sdf-labs/dbt-antlr/pull/207))
- *(runtime)* store lexer DFA edge targets as pointers ([#206](https://github.com/sdf-labs/dbt-antlr/pull/206))
- *(runtime)* cut the per-token overhead of the adaptive lexer ([#203](https://github.com/sdf-labs/dbt-antlr/pull/203))

## [0.17.0](https://github.com/sdf-labs/dbt-antlr/compare/dbt-antlr-runtime-v0.16.0...dbt-antlr-runtime-v0.17.0) - 2026-12-10

### Other

- *(runtime)* keep the value comparison of `PredictionContextRef::eq` out of line ([#196](https://github.com/sdf-labs/dbt-antlr/pull/196))
- *(runtime,codegen)* remove BaseParser::state and eliminate hot-path set_state writes ([#195](https://github.com/sdf-labs/dbt-antlr/pull/195))

### Tests

- *(runtime)* add TokenIter unit test and tidy Phase 4 review nits
- *(runtime-testsuite)* migrate general_tests.rs ad-hoc tests (XMLLexer, CSV, SimpleLR, ReferenceToATN)
- *(runtime-testsuite)* migrate static_lexer/generated.rs (CSV, XMLLexer, Spike) to StaticLexer descriptors
- *(runtime-testsuite)* migrate static_parser.rs hand-picked cases and codegen checks
- *(runtime-testsuite)* migrate shared_descent.rs (ParenExpr, DescentContext) to SharedDescent descriptors
- *(runtime-testsuite)* migrate sibling_invocations.rs hand-picked cases (LoopSubst, LoopSibling, PostfixSibling)
- *(runtime-testsuite)* migrate widened_tables.rs (WidenedPrecedence, WidenedTrust) to StaticParser descriptors
- *(runtime-testsuite)* migrate unsound_tables.rs (UnsoundSimple) to StaticParser/UnsoundSimple descriptor
- *(runtime-testsuite)* migrate full_context.rs (LoopVeto) to StaticParser/LoopVeto descriptor
- *(runtime-testsuite)* migrate perf.rs (Perf) to LeftRecursion/Perf descriptor
- delete the golden-diff tests and the unused `.interp`/`.tokens` files ([#185](https://github.com/sdf-labs/dbt-antlr/pull/185))

## [0.16.0](https://github.com/sdf-labs/dbt-antlr/compare/dbt-antlr-runtime-v0.15.0...dbt-antlr-runtime-v0.16.0) - 2026-12-09

### Added

- *(python,codegen)* element labels as properties of typed contexts ([#181](https://github.com/sdf-labs/dbt-antlr/pull/181))
- *(runtime,codegen)* [**breaking**] element labels in the C ABI, zero-copy ([#180](https://github.com/sdf-labs/dbt-antlr/pull/180))
- *(python,codegen)* token lists over `antlr_lex` with generated `<name>_lexer.py` modules ([#175](https://github.com/sdf-labs/dbt-antlr/pull/175))
- *(python,codegen)* CPython bindings with typed parse-tree generation (--python) ([#149](https://github.com/sdf-labs/dbt-antlr/pull/149))

### Fixed

- *(codegen)* keep labels on the wildcard (`t=.`, `xs+=.`) ([#183](https://github.com/sdf-labs/dbt-antlr/pull/183))
- *(runtime,codegen)* [**breaking**] keep list labels in arena lists, not in heap `Vec`s ([#178](https://github.com/sdf-labs/dbt-antlr/pull/178))

### Other

- *(runtime)* [**breaking**] remove the `recursion-limit` feature ([#174](https://github.com/sdf-labs/dbt-antlr/pull/174))
- *(runtime,codegen)* [**breaking**] re-enter guarded rules on a grown thread stack, up to a nesting limit; rename feature `stacker` to `deep-recursion` ([#171](https://github.com/sdf-labs/dbt-antlr/pull/171))
- *(codegen,runtime)* elide stacker guards with bounded unguarded stride (K=3) ([#170](https://github.com/sdf-labs/dbt-antlr/pull/170))
- *(runtime)* eliminate code bloat when feature=stacker is enabled ([#169](https://github.com/sdf-labs/dbt-antlr/pull/169))
- share one `Transition::match_set` across runtime and codegen ([#167](https://github.com/sdf-labs/dbt-antlr/pull/167))

## [0.15.0](https://github.com/sdf-labs/dbt-antlr/compare/dbt-antlr-runtime-v0.14.0...dbt-antlr-runtime-v0.15.0) - 2026-12-03

### Added

- *(runtime)* add wasm32 target support ([#161](https://github.com/sdf-labs/dbt-antlr/pull/161))

### Documentation

- drop references to the Java ANTLR upstream ([#159](https://github.com/sdf-labs/dbt-antlr/pull/159))

### Other

- *(runtime)* [**breaking**] move ATN code into an `atn` module ([#163](https://github.com/sdf-labs/dbt-antlr/pull/163))
- *(runtime)* replace thread-local spare bumps with bounded global pool ([#162](https://github.com/sdf-labs/dbt-antlr/pull/162))

### Tests

- *(runtime)* share one `CollectingErrorListener` across tests ([#164](https://github.com/sdf-labs/dbt-antlr/pull/164))

## [0.14.0](https://github.com/sdf-labs/dbt-antlr/compare/dbt-antlr-runtime-v0.13.0...dbt-antlr-runtime-v0.14.0) - 2026-12-01

### Other

- stamp generated files with the dbt-antlr version ([#155](https://github.com/sdf-labs/dbt-antlr/pull/155))

## [0.13.0](https://github.com/sdf-labs/dbt-antlr/compare/dbt-antlr-runtime-v0.12.0...dbt-antlr-runtime-v0.13.0) - 2026-12-01

### Added

- *(runtime,codegen)* add `antlr_lex` to the C ABI ([#154](https://github.com/sdf-labs/dbt-antlr/pull/154))
- *(runtime,codegen)* foundational C ABI for parse trees (--ffi) ([#148](https://github.com/sdf-labs/dbt-antlr/pull/148))

### Other

- *(runtime)* reuse arena bumps through a thread-local spare ([#152](https://github.com/sdf-labs/dbt-antlr/pull/152))
- *(runtime)* drop cast_to_ctx; virtualize `string_tree` ([#151](https://github.com/sdf-labs/dbt-antlr/pull/151))
- *(runtime)* outline cold path of Parser::resume_take ([#150](https://github.com/sdf-labs/dbt-antlr/pull/150))
- *(runtime,codegen)* stabilize C-overlay layout for TreeNode, LeafNodeInner, and CommonToken ([#144](https://github.com/sdf-labs/dbt-antlr/pull/144))

## [0.12.0](https://github.com/sdf-labs/dbt-antlr/compare/dbt-antlr-runtime-v0.11.0...dbt-antlr-runtime-v0.12.0) - 2026-11-24

### Fixed

- *(runtime)* mark TreeNode and NodeChildren !Freeze to fix release-mode DSE UB ([#141](https://github.com/sdf-labs/dbt-antlr/pull/141))

### Other

- *(runtime)* zero-allocation custom iterators for TreeNode and ParserRuleContext children/token getters ([#139](https://github.com/sdf-labs/dbt-antlr/pull/139))
- *(codegen)* remove contextSuperClass, omit no-op set_alt_number, and outline rule error recovery ([#136](https://github.com/sdf-labs/dbt-antlr/pull/136))

## [0.11.0](https://github.com/sdf-labs/dbt-antlr/compare/dbt-antlr-runtime-v0.10.2...dbt-antlr-runtime-v0.11.0) - 2026-11-23

### Other

- *(runtime)* slim rule-frame hot paths, devirtualize ErrorStrategyDelegate, and remove build_parse_trees ([#135](https://github.com/sdf-labs/dbt-antlr/pull/135))
- *(runtime)* inline 3 CST children in NodeChildren and merge payloads bump into contexts ([#134](https://github.com/sdf-labs/dbt-antlr/pull/134))
- *(runtime)* eliminate redundant CommonTokenStream lt(-1) scans and consume/seek overhead ([#133](https://github.com/sdf-labs/dbt-antlr/pull/133))
- *(codegen)* omit err_handler.sync calls under --static-dfa-only ([#129](https://github.com/sdf-labs/dbt-antlr/pull/129))

## [0.10.1](https://github.com/sdf-labs/dbt-antlr/compare/dbt-antlr-runtime-v0.10.0...dbt-antlr-runtime-v0.10.1) - 2026-11-19

### Fixed

- *(codegen)* keep guard roots of merged clean lineages ([#119](https://github.com/sdf-labs/dbt-antlr/pull/119))
- *(codegen)* do not attest a caller frame from the decision's empty context ([#91](https://github.com/sdf-labs/dbt-antlr/pull/91)) ([#117](https://github.com/sdf-labs/dbt-antlr/pull/117))
- *(codegen)* keep every call of a shared follow state in precedence tables ([#83](https://github.com/sdf-labs/dbt-antlr/pull/83)) ([#115](https://github.com/sdf-labs/dbt-antlr/pull/115))

### Tests

- *(runtime)* add WidenedPrecedence frontier witness ([#92](https://github.com/sdf-labs/dbt-antlr/pull/92)) ([#121](https://github.com/sdf-labs/dbt-antlr/pull/121))

## [0.10.0](https://github.com/sdf-labs/dbt-antlr/compare/dbt-antlr-runtime-v0.9.0...dbt-antlr-runtime-v0.10.0) - 2026-11-18

### Other

- *(codegen)* order DFA expansion at equal depth by config-set size ([#112](https://github.com/sdf-labs/dbt-antlr/pull/112))
- *(codegen)* retry conflict-free budget cutoffs with widening and bound late-escaping tables ([#105](https://github.com/sdf-labs/dbt-antlr/pull/105)) ([#107](https://github.com/sdf-labs/dbt-antlr/pull/107))
- *(codegen)* [**breaking**] build static parser DFA tables with DecisionTableBuilder ([#104](https://github.com/sdf-labs/dbt-antlr/pull/104))

## [0.9.0](https://github.com/sdf-labs/dbt-antlr/compare/dbt-antlr-runtime-v0.8.1...dbt-antlr-runtime-v0.9.0) - 2026-11-15

### Added

- *(codegen)* flag stack-hijack hazards on --static-dfa-only guarded states ([#102](https://github.com/sdf-labs/dbt-antlr/pull/102))
- *(codegen)* --explain differential fault localizer for static parser DFAs ([#97](https://github.com/sdf-labs/dbt-antlr/pull/97))
- *(codegen)* share accept states and minimize static parser tables ([#89](https://github.com/sdf-labs/dbt-antlr/pull/89))
- *(codegen)* configurable static parser DFA budgets ([#88](https://github.com/sdf-labs/dbt-antlr/pull/88))
- *(codegen,runtime)* keep stack guards under --static-dfa-only ([#79](https://github.com/sdf-labs/dbt-antlr/pull/79))

### Fixed

- *(codegen)* do not trust widened contexts in static parser tables ([#90](https://github.com/sdf-labs/dbt-antlr/pull/90))

### Other

- Fix Cargo 1.100 warnings ([#99](https://github.com/sdf-labs/dbt-antlr/pull/99))
- *(codegen,runtime)* make the LL(1) lookahead linear in the call depth ([#76](https://github.com/sdf-labs/dbt-antlr/pull/76))
- *(runtime,codegen)* flat packed static parser table image, embedded zero-copy ([#72](https://github.com/sdf-labs/dbt-antlr/pull/72))
- *(runtime,codegen)* flat packed static lexer DFA image, embedded zero-copy ([#67](https://github.com/sdf-labs/dbt-antlr/pull/67))

## [0.8.1](https://github.com/sdf-labs/dbt-antlr/compare/dbt-antlr-runtime-v0.8.0...dbt-antlr-runtime-v0.8.1) - 2026-11-11

### Fixed

- *(runtime)* merge all overlapped intervals in IntervalSetBuf::add_interval ([#68](https://github.com/sdf-labs/dbt-antlr/pull/68))

## [0.8.0](https://github.com/sdf-labs/dbt-antlr/compare/dbt-antlr-runtime-v0.7.0...dbt-antlr-runtime-v0.8.0) - 2026-11-10

### Added

- *(runtime)* add prediction perf counters behind `perf-counters` feature ([#65](https://github.com/sdf-labs/dbt-antlr/pull/65))

### Other

- *(runtime)* mark static lexer unchecked accessors unsafe ([#66](https://github.com/sdf-labs/dbt-antlr/pull/66))
- *(runtime)* use CacheProvider trait object in BaseATNSimulator ([#64](https://github.com/sdf-labs/dbt-antlr/pull/64))
- *(runtime)* eliminate per-file heap allocations and lock ops in static lexer ([#63](https://github.com/sdf-labs/dbt-antlr/pull/63))
- *(runtime)* inline static lexer skip loop and eliminate post-match overhead ([#62](https://github.com/sdf-labs/dbt-antlr/pull/62))
- *(runtime)* shrink CommonToken to 24B and inline token emission ([#61](https://github.com/sdf-labs/dbt-antlr/pull/61))
- *(runtime)* eliminate static lexer match_token setup and register spills ([#60](https://github.com/sdf-labs/dbt-antlr/pull/60))
- *(runtime)* optimize static lexer DFA character scanning and inner walk loop ([#59](https://github.com/sdf-labs/dbt-antlr/pull/59))
- *(runtime)* avoid detaching LexerATNSimulator per token in BaseLexer ([#55](https://github.com/sdf-labs/dbt-antlr/pull/55))
- *(runtime)* make LexerAction and Accel word-shaped #[repr(C, u32)] enums ([#53](https://github.com/sdf-labs/dbt-antlr/pull/53))

## [0.7.0](https://github.com/sdf-labs/dbt-antlr/compare/dbt-antlr-runtime-v0.6.2...dbt-antlr-runtime-v0.7.0) - 2026-11-03

### Added

- *(g4-parser,runtime,codegen)* dogfood static DFA tables on the g4 front-end (Phase 7.1) ([#50](https://github.com/sdf-labs/dbt-antlr/pull/50))
- *(codegen,runtime)* shared-descent groups for static parser tables (Phase 6) ([#42](https://github.com/sdf-labs/dbt-antlr/pull/42))

### Fixed

- *(runtime)* detect recursive lexer contexts on first recursive rule entry ([#51](https://github.com/sdf-labs/dbt-antlr/pull/51))

## [0.6.2](https://github.com/sdf-labs/dbt-antlr/compare/dbt-antlr-runtime-v0.6.1...dbt-antlr-runtime-v0.6.2) - 2026-11-02

### Added

- *(codegen)* guarded-iterate escape for precedence-loop decisions (Phase 5.3) ([#46](https://github.com/sdf-labs/dbt-antlr/pull/46))

## [0.6.1](https://github.com/sdf-labs/dbt-antlr/compare/dbt-antlr-runtime-v0.6.0...dbt-antlr-runtime-v0.6.1) - 2026-11-01

### Fixed

- *(codegen)* attribute consumption after a decision by invocation, not by rule ([#45](https://github.com/sdf-labs/dbt-antlr/pull/45))
- *(runtime)* give prediction contexts a distinct empty return state ([#43](https://github.com/sdf-labs/dbt-antlr/pull/43))

## [0.6.0](https://github.com/sdf-labs/dbt-antlr/compare/dbt-antlr-runtime-v0.5.0...dbt-antlr-runtime-v0.6.0) - 2026-10-30

### Added

- *(codegen)* parser static DFA coverage enrichments (Phase 5.1 + 5.2) ([#39](https://github.com/sdf-labs/dbt-antlr/pull/39))
- *(runtime,codegen)* parser static DFA tables end-to-end ([#38](https://github.com/sdf-labs/dbt-antlr/pull/38)) ([#38](https://github.com/sdf-labs/dbt-antlr/pull/38))
- *(codegen)* classify parser decisions for the static DFA pass ([#37](https://github.com/sdf-labs/dbt-antlr/pull/37))
- *(codegen)* parser static DFA pass scaffolding and generated-code slim-down ([#25](https://github.com/sdf-labs/dbt-antlr/pull/25))

### Other

- bake the 'static ATN convention into the compiled units ([#36](https://github.com/sdf-labs/dbt-antlr/pull/36))
- *(codegen)* drop the tool-side lexer ATN copy ([#34](https://github.com/sdf-labs/dbt-antlr/pull/34))

## [0.5.0](https://github.com/sdf-labs/dbt-antlr/compare/dbt-antlr-runtime-v0.4.0...dbt-antlr-runtime-v0.5.0) - 2026-10-28

### Added

- *(codegen)* emit optimization manifest for --static-lexer-dfa ([#30](https://github.com/sdf-labs/dbt-antlr/pull/30))

### Other

- *(codegen)* integrate static_lexer_dfa into the optimization pipeline ([#28](https://github.com/sdf-labs/dbt-antlr/pull/28))

## [0.4.0](https://github.com/sdf-labs/dbt-antlr/compare/dbt-antlr-runtime-v0.3.0...dbt-antlr-runtime-v0.4.0) - 2026-10-17

### Other

- *(runtime)* remove eof_chain bound and split match_static ([#24](https://github.com/sdf-labs/dbt-antlr/pull/24))
- *(runtime)* deduplicate lexer grammar fixtures ([#23](https://github.com/sdf-labs/dbt-antlr/pull/23))
- *(runtime)* group static lexer fixtures and tests ([#20](https://github.com/sdf-labs/dbt-antlr/pull/20))

## [0.3.0](https://github.com/sdf-labs/dbt-antlr/compare/dbt-antlr-runtime-v0.2.1...dbt-antlr-runtime-v0.3.0) - 2026-10-16

### Other

- *(runtime)* compile simple recursive comment rules to CountedExclusion run_scan ([#19](https://github.com/sdf-labs/dbt-antlr/pull/19))
- *(runtime)* simplify static lexer Accel and run_scan without newline special-casing ([#18](https://github.com/sdf-labs/dbt-antlr/pull/18))
- *(runtime)* lazy token line/column resolution via shared SourceInfo ([#17](https://github.com/sdf-labs/dbt-antlr/pull/17))
- Add compile-time static lexer DFA tables behind --static-lexer-dfa ([#15](https://github.com/sdf-labs/dbt-antlr/pull/15))

## [0.1.0](https://github.com/sdf-labs/dbt-antlr/releases/tag/dbt-antlr-runtime-v0.1.0) - 2026-10-09

### Other

- CI, build-script codegen, and workspace hardening
- Rust port of the dbt ANTLR4 tool, runtime, and conformance suite
