Result: done
Files: crates/nikaia-compiler/src/emit_stmt.nika crates/nikaia-compiler/src/lowered/emit_stmt.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/kani_mode_unwinds_a_loop_over_an_inclusive_range.nika tests/compiler/tests/kani_mode_unwinds_a_loop_over_an_inclusive_range.stdout
Partial: crates/nikaia-compiler/src/lowered.rs
Commit: Kani mode: a `for` over an inclusive range is unwound, not contracted
Body: Kani 0.68 has `KaniIntoIter` for `Range` and none for `RangeInclusive`, so the `loop_invariant` on `for i in a..=b` failed the crate's build (E0277). Such a loop is now reported unwound (ADR-proof-kani-v1 D2, D5).
Part: #4163
Gate: green
Reviewed: 10c73a6d1eda73d6c7735206f1a078ac42e889e419ebffa6504ea2bdfad33bbc
Pushed: local 0318a0a734ced4adeaebb71d786e4fb87cd3f31a
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDu2vdXFhv7n2QcGAcj
