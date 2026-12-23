Result: done
Files: crates/nikaia-compiler/src/check_decls.nika crates/nikaia-compiler/src/check_reports.nika crates/nikaia-compiler/src/ledger_ops.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_decls.rs crates/nikaia-compiler/src/lowered/check_reports.rs crates/nikaia-compiler/src/lowered/ledger_ops.rs crates/nikaia-compiler/src/lowered/traits.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia-compiler/src/traits.nika tests/compiler/tests/a_bound_by_a_rust_trait.nika tests/compiler/tests/a_bound_by_a_rust_trait.stdout tests/compiler/tests/a_recorded_rust_impl_meets_a_bound.nika tests/compiler/tests/a_recorded_rust_impl_meets_a_bound.stdout tests/compiler/tests/an_unmet_rust_trait_bound_is_refused.nika tests/compiler/tests/an_unmet_rust_trait_bound_is_refused.stdout
Commit: ADR-rust-traits-v1 D5: a bound names a described Rust trait
Body: A bound by a described Rust trait no longer fails open: answers_for (check_decls.nika, the call-site check) and bound_met (traits.nika, trait arguments and associated types) ask it as a Nikaia trait, met by the package's own impl or by a Rust impl the description records; described_into (ledger_ops.nika) now merges the descriptions' recorded impls into the library's implementations, so `shapes::Circle().twice()` resolves too; NK1164 for a crate's type helps with the `[impl."<trait> for <type>"]` record instead of an impl the orphan rule refuses. Items 1 and 2 already printed before (the bound was never asked); item 3's test was accepted on the old binary (both shapes `Checked`).
Fixes: #4110
Pushed: local 0cc9fe2f46b1e94c33a519816236665ec31cde3a
Tests: new a_bound_by_a_rust_trait (5), a_recorded_rust_impl_meets_a_bound (15, 30), an_unmet_rust_trait_bound_is_refused (NK1164 twice; old binary: both `Checked src/main.nika`); `nikaia test --both-settings --filter rust_trait` 11 ok; pre-push green (expectations 965); clippy, fmt clean
Gate: green
Deviation: the tests write `shapes::Area` instead of the issue probe's `use shapes::Area` / `T: Area` and `Vec` instead of `List`: `use` takes a package only (NK1337) and `List` is no type (NK1135)
Found: none
Needs: none
Changelog: A bound may name a described Rust trait: `fn total[T: shapes::Area](..)` is met by a Nikaia `impl shapes::Area` or a Rust impl the description records as `[impl."shapes::Area for shapes::Circle"]`; any other type is NK1164.
Issue: wrong I7: `bound_met` is not the call-site check, `answers_for` (check_decls.nika) is, and it failed open for every trait the package does not declare, so items 1 and 2 already printed; broke I5: the probe uses `use shapes::Area` (NK1337) and `List[Square](..)` (NK1135), it never ran
Owner: none
Comment: none
Friction: none
Disk freed: none (cache 1.1G, 43G free, no new entry over 100 MB)
Reviewed: 9971b83f91fb4812e59b5ac03e17ab47916d794f6ff77f382404c4b6c4a26423
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgjRw4muv7VDzhwED8
Supervisor: 2026-12-19: auto-accepted (Result/Deviation as written)
