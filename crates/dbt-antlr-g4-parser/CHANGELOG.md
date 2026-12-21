# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.20.0](https://github.com/sdf-labs/dbt-antlr/compare/dbt-antlr-g4-parser-v0.19.0...dbt-antlr-g4-parser-v0.20.0) - 2026-12-21

### Other

- *(runtime,codegen)* [**breaking**] compact static parser DFA rows with per-table token classes ([#223](https://github.com/sdf-labs/dbt-antlr/pull/223))
- *(runtime,codegen)* [**breaking**] make static DFA `from_image` unsafe and validate only the preamble ([#221](https://github.com/sdf-labs/dbt-antlr/pull/221))

## [0.19.0](https://github.com/sdf-labs/dbt-antlr/compare/dbt-antlr-g4-parser-v0.18.0...dbt-antlr-g4-parser-v0.19.0) - 2026-12-17

### Other

- *(runtime)* [**breaking**] share parser-generic runtime code with `dyn Parser` ([#216](https://github.com/sdf-labs/dbt-antlr/pull/216))

## [0.18.0](https://github.com/sdf-labs/dbt-antlr/compare/dbt-antlr-g4-parser-v0.17.1...dbt-antlr-g4-parser-v0.18.0) - 2026-12-14

### Added

- *(atn)* [**breaking**] replace PATN v3 and lexer v4 serialization with compact binary ATN format ([#214](https://github.com/sdf-labs/dbt-antlr/pull/214))

### Other

- *(runtime,codegen)* deferred zero-cost error synchronization across all parser modes ([#213](https://github.com/sdf-labs/dbt-antlr/pull/213))

## [0.17.0](https://github.com/sdf-labs/dbt-antlr/compare/dbt-antlr-g4-parser-v0.16.0...dbt-antlr-g4-parser-v0.17.0) - 2026-12-10

### Other

- *(runtime,codegen)* remove BaseParser::state and eliminate hot-path set_state writes ([#195](https://github.com/sdf-labs/dbt-antlr/pull/195))

## [0.16.0](https://github.com/sdf-labs/dbt-antlr/compare/dbt-antlr-g4-parser-v0.15.0...dbt-antlr-g4-parser-v0.16.0) - 2026-12-09

### Other

- *(runtime,codegen)* [**breaking**] re-enter guarded rules on a grown thread stack, up to a nesting limit; rename feature `stacker` to `deep-recursion` ([#171](https://github.com/sdf-labs/dbt-antlr/pull/171))
- *(codegen,runtime)* elide stacker guards with bounded unguarded stride (K=3) ([#170](https://github.com/sdf-labs/dbt-antlr/pull/170))

## [0.15.0](https://github.com/sdf-labs/dbt-antlr/compare/dbt-antlr-g4-parser-v0.14.0...dbt-antlr-g4-parser-v0.15.0) - 2026-12-03

### Added

- *(runtime)* add wasm32 target support ([#161](https://github.com/sdf-labs/dbt-antlr/pull/161))

### Other

- *(runtime)* [**breaking**] move ATN code into an `atn` module ([#163](https://github.com/sdf-labs/dbt-antlr/pull/163))

## [0.14.0](https://github.com/sdf-labs/dbt-antlr/compare/dbt-antlr-g4-parser-v0.13.0...dbt-antlr-g4-parser-v0.14.0) - 2026-12-01

### Other

- stamp generated files with the dbt-antlr version ([#155](https://github.com/sdf-labs/dbt-antlr/pull/155))

## [0.13.0](https://github.com/sdf-labs/dbt-antlr/compare/dbt-antlr-g4-parser-v0.12.0...dbt-antlr-g4-parser-v0.13.0) - 2026-12-01

### Other

- *(runtime,codegen)* stabilize C-overlay layout for TreeNode, LeafNodeInner, and CommonToken ([#144](https://github.com/sdf-labs/dbt-antlr/pull/144))

## [0.12.0](https://github.com/sdf-labs/dbt-antlr/compare/dbt-antlr-g4-parser-v0.11.0...dbt-antlr-g4-parser-v0.12.0) - 2026-11-24

### Other

- *(runtime)* zero-allocation custom iterators for TreeNode and ParserRuleContext children/token getters ([#139](https://github.com/sdf-labs/dbt-antlr/pull/139))
- *(codegen)* remove contextSuperClass, omit no-op set_alt_number, and outline rule error recovery ([#136](https://github.com/sdf-labs/dbt-antlr/pull/136))

## [0.11.0](https://github.com/sdf-labs/dbt-antlr/compare/dbt-antlr-g4-parser-v0.10.2...dbt-antlr-g4-parser-v0.11.0) - 2026-11-23

### Other

- *(runtime)* slim rule-frame hot paths, devirtualize ErrorStrategyDelegate, and remove build_parse_trees ([#135](https://github.com/sdf-labs/dbt-antlr/pull/135))

## [0.9.0](https://github.com/sdf-labs/dbt-antlr/compare/dbt-antlr-g4-parser-v0.8.1...dbt-antlr-g4-parser-v0.9.0) - 2026-11-15

### Added

- *(codegen)* per-grammar optimization manifests with a decision inventory ([#96](https://github.com/sdf-labs/dbt-antlr/pull/96))
- *(codegen)* share accept states and minimize static parser tables ([#89](https://github.com/sdf-labs/dbt-antlr/pull/89))
- *(codegen,runtime)* keep stack guards under --static-dfa-only ([#79](https://github.com/sdf-labs/dbt-antlr/pull/79))

### Other

- Fix Cargo 1.100 warnings ([#99](https://github.com/sdf-labs/dbt-antlr/pull/99))
- *(runtime,codegen)* flat packed static parser table image, embedded zero-copy ([#72](https://github.com/sdf-labs/dbt-antlr/pull/72))
- *(runtime,codegen)* flat packed static lexer DFA image, embedded zero-copy ([#67](https://github.com/sdf-labs/dbt-antlr/pull/67))

## [0.7.0](https://github.com/sdf-labs/dbt-antlr/compare/dbt-antlr-g4-parser-v0.6.2...dbt-antlr-g4-parser-v0.7.0) - 2026-11-03

### Added

- *(g4-parser,runtime,codegen)* dogfood static DFA tables on the g4 front-end (Phase 7.1) ([#50](https://github.com/sdf-labs/dbt-antlr/pull/50))

## [0.6.0](https://github.com/sdf-labs/dbt-antlr/compare/dbt-antlr-g4-parser-v0.5.0...dbt-antlr-g4-parser-v0.6.0) - 2026-10-30

### Added

- *(codegen)* parser static DFA pass scaffolding and generated-code slim-down ([#25](https://github.com/sdf-labs/dbt-antlr/pull/25))

### Other

- *(codegen)* emit ATN and lexer table words as static arrays ([#41](https://github.com/sdf-labs/dbt-antlr/pull/41))
- *(codegen)* drop the tool-side packed parser ATN ([#35](https://github.com/sdf-labs/dbt-antlr/pull/35))

## [0.2.1](https://github.com/sdf-labs/dbt-antlr/compare/dbt-antlr-g4-parser-v0.2.0...dbt-antlr-g4-parser-v0.2.1) - 2026-10-12

### Other

- regenerate checked-in recognizers on the release PR ([#11](https://github.com/sdf-labs/dbt-antlr/pull/11))

### Tests

- unbreak main after 0.2.0, and give release PRs CI ([#9](https://github.com/sdf-labs/dbt-antlr/pull/9))

## [0.1.0](https://github.com/sdf-labs/dbt-antlr/releases/tag/dbt-antlr-g4-parser-v0.1.0) - 2026-10-09

### Other

- CI, build-script codegen, and workspace hardening
- Rust port of the dbt ANTLR4 tool, runtime, and conformance suite
