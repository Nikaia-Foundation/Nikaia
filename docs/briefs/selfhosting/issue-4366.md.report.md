Result: done
Files: crates/nikaia-compiler/src/check_core_expr.nika crates/nikaia-compiler/src/ledger.nika crates/nikaia-compiler/src/ledger_items.nika crates/nikaia-compiler/src/ledger_ops.nika crates/nikaia-compiler/src/ledger_text.nika crates/nikaia-compiler/src/ty.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_expr.rs crates/nikaia-compiler/src/lowered/ledger.rs crates/nikaia-compiler/src/lowered/ledger_items.rs crates/nikaia-compiler/src/lowered/ledger_ops.rs crates/nikaia-compiler/src/lowered/ledger_text.rs crates/nikaia-compiler/src/lowered/ty.rs crates/nikaia-compiler/src/nikaia.proofs docs/specification/30-nikaia-tooling.md packages/logic/nikaia.contracts tests/build-time/nikaia.contracts tests/compiler/tests/known/a_pub_comptime_of_a_dependency_reads_as_its_type.nika tests/compiler/tests/known/a_pub_comptime_of_a_dependency_reads_as_its_type.stdout tests/compiler/tests/a_pub_comptime_of_a_dependency_reads_as_its_type.nika tests/compiler/tests/a_pub_comptime_of_a_dependency_reads_as_its_type.stdout
Commit: A dependency's pub comptime is published in its ledger and reads as its type
Body: Cause traced: the ledger (Part III 13.5) had no table for constants, so check_core_expr_path could not type pkg::NAME of a dependency's pub comptime (Part I 9.2) and it fell to Ty::Unknown (NK1245, or NK1343 where rustc then refused). Now ledger_items publishes each pub comptime's type ([const."NAME"] type = ..., declared, or a literal's Part I 2.4 type), ledger_text writes it, ledger reads it, absorb_into qualifies it per dependency, check_core_expr_path reads it from world.library/own. packages/logic and tests/build-time contracts regenerated; Part III 13.5 names the table.
Fixes: #4366
Tests: known test a_pub_comptime_of_a_dependency_reads_as_its_type failed on the unfixed compiler (3x NK1343, exit 101), passes now and was moved by --known; --both-settings --filter comptime 48/48; perfect_hash, pre_push_walk_version, 3 ledger-printing tests ok; issue probe (crates/nikaia with compiler::RESULT_POSITION.clone(), lower-std on a HEAD copy) clean, was NK1245; clippy clean; pre-push green
Gate: green
Deviation: LEDGER_INFERENCE (crates/nikaia/src/ledger_columns.nika) not renamed: the inference is unchanged and a renamed name rewrites 43 committed nikaia.derived; a believed older contract only lacks the const tables (the old NK1245), it answers nothing wrong
Found:
Needs:
Changelog: A dependency's pub comptime reads as its type: the ledger publishes it as [const."NAME"] with its type (Part I 9.2, Part III 13.5)
Issue: ok
Comment: #4183 compiler::RESULT_POSITION now reads from crates/nikaia (fix for #4366); ledger_columns.nika's local KEEP_RESULT copy can go
Friction: the known test's first draft guessed fs::read_text (NK1171) and a String-typed let of .text() (NK1103); an if-expression arm of string literals into Ty::Named.name drew NK1106 and NK1103 until the literal went straight into the field
Reviewed: 6251090cb022b8228c7f3089ca7b5ef5b8414397d39efaa27275eaf7c17444c8
Pushed: local 1017e84611a1ca8480cfa1b5fe9dac7c88495986
Disk freed: none, target/nikaia-project-tests 2.9G, / 16G free; no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgjRw4muv7VDzhwED8
Supervisor: 2026-12-20: accepted; the name LEDGER_INFERENCE stays, a rename that rewrites 43 derived files without changing the inference is churn.
