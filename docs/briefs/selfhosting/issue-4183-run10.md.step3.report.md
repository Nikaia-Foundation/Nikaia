Result: done
Files: crates/nikaia-compiler/src/contracts_core.nika crates/nikaia/contracts/crate.contracts crates/nikaia/src/bounds.rs crates/nikaia/src/bounds_report.rs crates/nikaia/src/build_env.rs crates/nikaia/src/build_eval_host.rs crates/nikaia/src/check.nika crates/nikaia/src/comptime_run.rs crates/nikaia/src/contracts/mod.rs crates/nikaia/src/describe.rs crates/nikaia/src/emit/mod.rs crates/nikaia/src/grammar_run.rs crates/nikaia/src/ledger_columns.nika crates/nikaia/src/lib.rs crates/nikaia/src/lowered.rs crates/nikaia/src/lowered/check.rs crates/nikaia/src/lowered/ledger_columns.rs crates/nikaia/src/lowered/panics.rs crates/nikaia/src/lowered/trust.rs crates/nikaia/src/migrate.rs crates/nikaia/src/modules.rs crates/nikaia/src/nikaia.proofs crates/nikaia/src/one_variant.rs crates/nikaia/src/panics.nika crates/nikaia/src/project.rs crates/nikaia/src/prove.rs crates/nikaia/src/specbook.rs crates/nikaia/src/sysroot.rs crates/nikaia/src/testing.rs crates/nikaia/src/text_tiers.rs crates/nikaia/src/trust.nika crates/nikaia/src/views.rs docs/analysis-at-scale.md docs/bootstrap.md crates/nikaia/src/build_state.rs crates/nikaia/src/contracts.nika crates/nikaia/src/lowered/contracts.rs 
Commit: Move the ledger's inference and std's ledger entries of crates/nikaia into Nikaia
Part: #4183
Tests: 346 it tests over contracts, ledgers, pausing, touches, views, modules, proofs; lower-std fixpoint; lower-std --findings unchanged; clippy
Gate: red walk-version (bounds.rs changes type paths only; the raise follows as its own commit)
Changelog: none
Reviewed: e42521c6be1d1cff59697fc26f21c8821a3a078057ad38b2d85c0fedeef152ae
Pushed: local 5d268aab8896d1e972c22fd71176d8a045e56964
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtgiwyAuS2FF64javP
