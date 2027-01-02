# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Other

- Migrate parity workflow to Ruby 4.1 ([#332](https://github.com/expressir/expressir-rs/pull/332)) by @[object]

### Fixed

- Mirror EXPRESS-G DIM port sizing and layout spacing ([#329](https://github.com/expressir/expressir-rs/pull/329)) by @[object]

### Added

- EXPRESS-G DIM 0.2 emission and renderer bridge ([#1092](https://github.com/expressir/expressir-rs/pull/1092)) ([#324](https://github.com/expressir/expressir-rs/pull/324))
- SARIF 2.1.0 and validation receipts in core, C ABI, PyO3, wasm and CLI ([#1102](https://github.com/expressir/expressir-rs/pull/1102)) ([#325](https://github.com/expressir/expressir-rs/pull/325))
- SHACL 1.0 and JSON-LD export in core, C ABI, PyO3 and wasm ([#1093](https://github.com/expressir/expressir-rs/pull/1093)) ([#321](https://github.com/expressir/expressir-rs/pull/321))
- Publish container image and Homebrew formula ([#322](https://github.com/expressir/expressir-rs/pull/322))

### Fixed

- Port the OWL 2 export scope to the core ([#326](https://github.com/expressir/expressir-rs/pull/326))

### Other

- Incremental wire splice across edits (rs#1212) ([#318](https://github.com/expressir/expressir-rs/pull/318)) by @[object]

### Added

- C ABI header, Dockerfile, Homebrew formula, docs (rs#314) by @[object]

### Other

- Pin wasm-pack v0.15.2 for the TS vendor build by @[object]

### Other

- Linear span-scope map for the tagged remark fallback (rs#302) by @[object]

### Added

- Schema inventory, format options, wasm Session, compiled-set/batch handles by @[object]

### Added

- Export remarks scan, P28 readers, interop, evaluator, schema compare/patch, incremental session by @[object]

### Added

- Lsp symbols/rename C ABI, full PyO3 surface, wasm concat source fallback by @[object]

### Other

- Delegate normalize to parsanol's to_parslet_compatible by @[object]
- Adopt parsanol 1.8.40: edit-aware VM session, indexed normalize, SRL re-baseline by @[object]

### Other

- Satisfy clippy needless_range_loop by @[object]
- Allocation-lean normalize round 2 and direct VM drive ([#1009](https://github.com/expressir/expressir-rs/pull/1009)) by @[object]

### Other

- Allocation-lean normalize and borrowed-arena extraction ([#984](https://github.com/expressir/expressir-rs/pull/984)) by @[object]
- Re-baseline the SRL stage split post-VM (expressir#983) by @[object]
- Use REST for PR lookups and body updates by @[object]

### Fixed

- Keep the bytecode VM off wasm32 by @[object]

### Other

- Core-tag fan-out — refresh the expressir-ts vendored wasm and repair bump branches ([#271](https://github.com/expressir/expressir-rs/pull/271)) ([#276](https://github.com/expressir/expressir-rs/pull/276)) by @[object]

### Other

- Emit check_string_no_schema for unknown schema prefixes (expressir#982) ([#274](https://github.com/expressir/expressir-rs/pull/274)) by @[object]
- Core-tag fan-out — submodule-bump PRs in expressir-py/expressir-ts on release ([#271](https://github.com/expressir/expressir-rs/pull/271)) ([#273](https://github.com/expressir/expressir-rs/pull/273)) by @[object]

### Fixed

- Bump pyo3 0.22 -> 0.29 (Dependabot security alerts) ([#269](https://github.com/expressir/expressir-rs/pull/269)) by @[object]

### Other

- SRL-corpus parity gate and cold-open/edit bench ([#254](https://github.com/expressir/expressir-rs/pull/254)) ([#265](https://github.com/expressir/expressir-rs/pull/265)) by @[object]
- Adopt the parsanol bytecode VM for ParsedTree::parse (parsanol 1.8.33, rs#1134) ([#264](https://github.com/expressir/expressir-rs/pull/264)) by @[object]

### Added

- IncrementalSession — edit-driven re-parse with wire parity ([#254](https://github.com/expressir/expressir-rs/pull/254)) ([#260](https://github.com/expressir/expressir-rs/pull/260)) by @[object]

### Other

- Expressir org URLs, EXPRESSIR_CI_PAT_TOKEN; grammar sync from expressir/expressir ([#262](https://github.com/expressir/expressir-rs/pull/262)) by @[object]

### Other

- Ride parsanol 1.8.27: the ParserWorker shutdown hook (parsanol-rs#1106/#1108) ([#258](https://github.com/lutaml/expressir-rs/pull/258)) by @[object]
- Sync stale TODO.expressir-rs status headers with README and upstream state ([#256](https://github.com/lutaml/expressir-rs/pull/256)) by @[object]

### Other

- Ride parsanol 1.8.18: the PARG frontend compile fits a 1 MiB stack (parsanol-rs#1032) by @[object]

### Other

- Ride parsanol 1.8.17: the state DSL in the engine and the lint-order parity by @[object]

### Other

- Complete the eeng check-p11 catalog — the string family and the fun-return id by @[object]
- Ride parsanol 1.8.16: the eval-loop fixed-cost win and the hash-shadow deep-label dedup by @[object]

### Other

- Ride parsanol 1.8.15: the incremental snapshot-tier stack fix and PARG schema_version by @[object]

### Other

- Ride parsanol 1.8.14: the PARG state atoms (stack + counter + arm ids + copy/eq) by @[object]

### Other

- Ride parsanol 1.8.13: return the matched slice as the StateMatch value by @[object]

### Other

- Ride parsanol 1.8.12: definitive-failure retention and the probe-table diet by @[object]

### Other

- Ride parsanol 1.8.11: completion-certificate leaf probes close the mask gap by @[object]

### Other

- Ride parsanol 1.8.10: the boundary-edit fast path and the memoized partial resume by @[object]

### Other

- Ride parsanol 1.8.9: the probe frontier, recall spans, the memo diet ([#222](https://github.com/lutaml/expressir-rs/pull/222)) by @[object]

### Other

- Ride parsanol 1.8.8: the candidate-prefix quotient trie and the L3 close-out by @[object]

### Other

- The dispatch toolkit: batch Caller eligibility and the parsanol-rs#949 probes by @[object]

### Other

- Ride parsanol 1.8.5: the engine owns the deep-stack dispatch by @[object]

### Other

- The constants walker by @[object]
- Schema-body declarations in any order (expressir#847) by @[object]

### Other

- The deep-stack dispatch is a tail expression by @[object]
- Grant the deep stack at the engine entry (parsanol-rs#905) by @[object]

### Other

- TODO 12: closed — the normalization gate fails on 1.7.3 (measured) by @[object]

### Other

- Dispatch on a deep-stack thread (Windows 1 MiB main-thread stack overflows on deep schemas since parsanol 1.7.x) by @[object]
- Revert "diagnostic: surface the CLI child exit code and stderr in the CI log" by @[object]
- Surface the CLI child exit code and stderr in the CI log by @[object]
- Bump the engine: parsanol =1.5.37 -> =1.7.3 by @[object]

### Other

- A PyO3 module over the expr_* entry points (expressir._native) ([#199](https://github.com/lutaml/expressir-rs/pull/199)) by @[object]

### Other

- Parse_loop, the harness for an external CPU sampler ([#197](https://github.com/lutaml/expressir-rs/pull/197)) by @[object]
- Write the group reference entity plain in the adoc flavor ([#196](https://github.com/lutaml/expressir-rs/pull/196)) by @[object]
- Cache the schema children maps - resolve 496s -> 3s at 3MB ([#195](https://github.com/lutaml/expressir-rs/pull/195)) by @[object]
- Index the remark resolution - attach_untagged 47s -> 0.2s at 3MB ([#194](https://github.com/lutaml/expressir-rs/pull/194)) by @[object]
- Parsanol =1.5.37 — the recovery envelope's spans map by name (parsanol#788) by @[object]
- Release v2.5.3 ([#190](https://github.com/lutaml/expressir-rs/pull/190)) by @[object]

### Other

- Release v2.5.3 ([#189](https://github.com/lutaml/expressir-rs/pull/189)) by @[object]
- The eengine-style per-instance cross-reference report ([#188](https://github.com/lutaml/expressir-rs/pull/188)) by @[object]

### Other

- The eengine-style per-instance cross-reference report ([#188](https://github.com/lutaml/expressir-rs/pull/188)) by @[object]

### Other

- The schema parses ride an 8192 call-depth budget ([#627](https://github.com/lutaml/expressir-rs/pull/627)) by @[object]

### Other

- Ffi + wasm: the P21 recovery envelope over the C ABI and wasm ([#627](https://github.com/lutaml/expressir-rs/pull/627)) by @[object]

## [2.5.0] - 2026-11-27

### Changed

- The crate joins the family's 2.5.0 cut-over line: the gem shipped
  the deliberate remark-surface cut-over as 2.5.0, and the engine
  version follows (the ext pin v0.1.66 + ENGINE-COMPAT.json map the
  native bridge; the ext tag line stays v0.1.x by design).

### Other

- The deterministic parallel corpus sweep ([#627](https://github.com/lutaml/expressir-rs/pull/627)) by @[object]

### Fixed

- The plain form ends at END_SCHEMA; the pair test follows expressir main (lutaml/expressir#758) by @[object]
- The plain face keeps the comment after END_SCHEMA; (lutaml/expressir#758) by @[object]
- The supertype expression holds its operand remarks (expressir#757 mirror, attachment half) by @[object]
- Format writes comments in a supertype expression (lutaml/expressir#757) by @[object]
- A comment of several lines before a closing keyword is kept (lutaml/expressir#756) by @[object]
- Ask the code of a line, not a comment's text, for END_ lines (lutaml/expressir#755) by @[object]
- The plain form writes the source's own --IPn: comment lines (lutaml/expressir#753) by @[object]
- Format keeps the bare ABSTRACT of an entity (lutaml/expressir#752) by @[object]
- Format writes nested declarations in the order of the source (lutaml/expressir#751) by @[object]
- Format keeps the parentheses of a supertype expression (lutaml/expressir#750) by @[object]
- Format keeps a comment on its own line before END_SCHEMA in place (lutaml/expressir#749) by @[object]
- A block comment before a USE FROM clause leads the clause (lutaml/expressir#748) by @[object]
- Format keeps a comment on its own line before an entity section keyword (lutaml/expressir#747) by @[object]
- Format writes a block comment after the label of a WHERE rule (lutaml/expressir#746) by @[object]
- Format writes a comment between two CASE actions above the next label (lutaml/expressir#744) by @[object]
- Format keeps a comment before LOCAL or a nested declaration in place (lutaml/expressir#743) by @[object]
- Format keeps a comment in an IF whose THEN is on a later line (lutaml/expressir#745) by @[object]
- Format writes the comments in the item list of a SELECT where they stand (lutaml/expressir#741) by @[object]
- A comment after the opening parenthesis of an interface item list is written after it (lutaml/expressir#728) by @[object]
- A comment on its own line before END_ENTITY or END_TYPE is written before the keyword (lutaml/expressir#726) by @[object]
- Format writes the comments of an enumeration item and of a WHERE rule (lutaml/expressir#724) by @[object]

### Other

- The crate stays on the 2.4.x line by @[object]
- The tracked Cargo.lock leaves the gitignore by @[object]
- The P21 recovery envelope (expressir#627, first slice) by @[object]
- Lift the parsanol pin to =1.5.22 by @[object]
- The G.1.6 dependent-instantiability rule and function (lutaml/expressir#636) by @[object]
- The SHTOLO stage order rides the ruby build_longform (lutaml/expressir#636) by @[object]
- The provenance remark, the shtolo orchestrator, the C ABI and wasm expose (lutaml/expressir#636) by @[object]
- The lock rides parsanol 1.5.22 (lutaml/expressir#636) by @[object]
- Clippy + spell: the fold passes deny-warnings and the typos gate by @[object]
- The extensible enumeration and select folding (lutaml/expressir#636) by @[object]
- Prune, the supertype reductions and the entity conversions (lutaml/expressir#636) by @[object]
- The lock rides parsanol 1.5.21 (lutaml/expressir#636) by @[object]
- Subtype-constraint elimination (lutaml/expressir#636) + parsanol 1.5.21 by @[object]
- The SHTOLO G.1 stage-1 longform (lutaml/expressir#636) by @[object]
- Track Cargo.lock: parsanol floats to a VM-regressed release (the #496 short-parse is back in 1.5.20) by @[object]
- Bind concat_schema (lutaml/expressir#636) by @[object]
- The closure sort key folds inline by @[object]
- The concat core rides the C ABI and the wasm surface (lutaml/expressir#636) by @[object]
- The concatenated artifact over the resolved wire (lutaml/expressir#636) by @[object]
- The paren expectations ride expressir main's contract; fmt; the no-drift job reads main by @[object]
- The no-drift job reads the expressir branch of the same change by @[object]
- The no-drift job reads the expressir branch of the same change by @[object]
- Say the informal-proposition lines in words (the spell check reads IPn as On) by @[object]
- The no-drift job reads the expressir branch of the same change by @[object]
- The no-drift job reads the expressir branch of the same change by @[object]
- The no-drift job reads the expressir branch of the same change by @[object]
- The no-drift job reads the expressir branch of the same change by @[object]
- The no-drift job reads the expressir branch of the same change by @[object]
- The no-drift job reads the expressir branch of the same change by @[object]
- The no-drift job reads the expressir branch of the same change by @[object]
- The no-drift job reads the expressir branch of the same change by @[object]
- The no-drift job reads the expressir branch of the same change by @[object]
- The no-drift job reads the expressir branch of the same change by @[object]
- The no-drift job reads the expressir branch of the same change by @[object]
- The no-drift job reads the expressir branch of the same change by @[object]
- The no-drift job reads the expressir branch of the same change by @[object]
- Fresh parsanol everywhere by @[object]
- CONSTANT and UNIQUE same-line remarks keep rendering ([#735](https://github.com/lutaml/expressir-rs/pull/735)) by @[object]
- The core lane plain form keeps the same-line comments ([#733](https://github.com/lutaml/expressir-rs/pull/733)) by @[object]
- The spell gate reads IPn as On; say it in words by @[object]
- The plain form writes no informal-proposition lines from tagged descriptions ([#723](https://github.com/lutaml/expressir-rs/pull/723)) by @[object]
- The no-drift differential reads expressir main by @[object]
- The no-drift job reads the expressir branch of the same change by @[object]
- The no-drift differential rides expressir main again ([#133](https://github.com/lutaml/expressir-rs/pull/133)) by @[object]
- The printer keeps the parentheses of the source ([#707](https://github.com/lutaml/expressir-rs/pull/707)); the declarations follow the order of the source ([#711](https://github.com/lutaml/expressir-rs/pull/711)) ([#131](https://github.com/lutaml/expressir-rs/pull/131)) by @[object]
- Keep_untagged_remarks on the core lane ([#130](https://github.com/lutaml/expressir-rs/pull/130)) by @[object]
- Cargo fmt by @[object]
- The tail-append skips every placed remark; the first end-scope remark keeps its space by @[object]
- Every legacy scope remark is written; informal propositions render by @[object]
- The parity lane rides expressir main again by @[object]
- Revert "the parg copy tracks expressir's grammar-parg source" by @[object]
- The parg copy tracks expressir's grammar-parg source by @[object]
- Cargo fmt by @[object]
- String literals: the doubled apostrophe escape, and bodies that start with a blank by @[object]
- The stripped formatter drops remark blocks again; parsanol tracks the 1.5 line by @[object]
- Cargo fmt by @[object]
- Owners render their tagged descriptions; bare -- comments survive (#694, #696, #691) by @[object]
- Restore the vendored lane's own ext build by @[object]
- The LSP walk does not span through attached remarks by @[object]
- The vendored lane's ext rides this PR's engine for the parity gates by @[object]
- Clippy, fmt, and the PR-scoped ruby-lane checkout by @[object]
- Every tail remark is written next to the token it followed ([#693](https://github.com/lutaml/expressir-rs/pull/693)) by @[object]
- The LSP symbols gate goes required; both LSP gates wired into CI (rs#567) by @[object]
- The schema's tagged description survives a source round trip by @[object]
- The inventory gate goes required: byte-exact against the ruby walk (rs#567) ([#122](https://github.com/lutaml/expressir-rs/pull/122)) by @[object]
- The INSERT keyword byte + the generalized assignment-target rule (rs#567) ([#121](https://github.com/lutaml/expressir-rs/pull/121)) by @[object]
- Add the Ribose CLA section by @[object]
- Release v2.4.69 ([#111](https://github.com/lutaml/expressir-rs/pull/111)) by @[object]
- The supertype stamp narrows to the bare factor; the LHS/RHS qualifier convention settles (rs#567) ([#119](https://github.com/lutaml/expressir-rs/pull/119)) by @[object]
- Untagged remarks differentiate from renderable remarks ([#679](https://github.com/lutaml/expressir-rs/pull/679)) by @[object]
- The inventory capture-START conventions: attributes, UNIQUE qualifiers, the supertype keyword (rs#567) ([#116](https://github.com/lutaml/expressir-rs/pull/116)) by @[object]
- Release-plz rides LUTAML_CI_PAT_TOKEN by @[object]

### Fixed

- The wasm population wrapper follows the renamed serializer by @[object]

### Other

- The crate carries the shared version line (2.4.69) by @[object]
# Changelog

Generated by [release-plz](https://release-plz.dev) on every release.
