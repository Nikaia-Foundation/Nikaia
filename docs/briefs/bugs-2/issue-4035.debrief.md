1. Most time: two build and `lower-std` cycles, and two background rounds of touched tests, clippy and pre-push. Most avoidable turns: `nikaia fmt` rewrote hundreds of old lines, so I redid the edits on HEAD's text; one edit script stopped on a bad assert; my package test hit a second defect (untyped pattern fields).
2. Looked up: who calls `error_type`; that `CheckFacts::thrown_types` already holds the checker's type; how #4034 resolved pattern aliases (its commit); that known tests sit one directory deeper than `tests/`.
3. Ran: probes on old and new binary, the three new tests, 12 `--filter` groups, clippy twice, pre-push twice (expectations 1006 tests each). Wasted: several probes with my own slips (`b"x"`, `throws` on a lambda, a wrong field name, a `sed` that broke `use std::io`). Not run: crate unit tests, though builder.md asks for them and I changed `emit/host.rs`.
4. One change: have builder.md say to run `nikaia fmt` on a scratch copy and take over only your own hunks while #4100 is open.
5. The issue:
   - `knowledge: Core | CheckFacts::thrown_types holds the resolved type of a thrown value by node id; ask it before throws.nika's error_type, which reads only the spelling.`
   - Otherwise `complete`: its probe reproduced as written and its suspected cause was right.
6. Traps:
   - `Fact: Probes | Give each probe its own directory: files in one directory share nikaia.contracts, so same-named functions draw stray NK2402 warnings.`
   - `Fact: Probes | A test in tests/known/ that finds the repository by counting parents of env::current_main() is one level off there; put a test that needs packages/ straight into tests/.`
   - `Fact: Lowering and lower-std | A struct pattern's fields are read with pattern_fields in check_patterns.nika, since self.structs alone misses std and package structs.`
7. Same area:
   - `Fact: Errors and throws | Key files: throws.nika (walk, error_type, raw_sink_error), ledger_columns.nika (contribution), check_core_places.nika (a lambda's throws), emit_core_flow.nika (emitting a throw).`
   - `Fact: Errors and throws | nikaia test --filter throw ran 72 tests and --filter catch 74, all green (2026-12-23, tree of 7ba59763).`
