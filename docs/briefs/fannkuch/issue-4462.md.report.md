Result: done
Files: benches/game/fannkuch-redux/speed.nika crates/nikaia-compiler/src/check_core_stmt.nika crates/nikaia-compiler/src/check_flow.nika crates/nikaia-compiler/src/check_simd.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_stmt.rs crates/nikaia-compiler/src/lowered/check_flow.rs crates/nikaia-compiler/src/lowered/check_simd.rs crates/nikaia-compiler/src/nikaia.proofs docs/specification/adr/adr-377.md tests/compiler/tests/known/simd_lookup_wrapped_flip.nika tests/compiler/tests/known/simd_lookup_wrapped_flip.stdout tests/compiler/tests/simd_lookup_wrapped_flip.nika tests/compiler/tests/simd_lookup_wrapped_flip.stdout tests/compiler/tests/simd_lookup_wrapped_unparted.nika tests/compiler/tests/simd_lookup_wrapped_unparted.stderr
Commit: ADR-377 D10: a select on a wrapping_sub's top half proves a lookup's index; fannkuch-redux speed.nika drops the flip's mask: 68.9 instructions a permutation at x86-64-v3 (was 75.4)
Body: The checker records for a `let` (not `let mut`) of an unsigned `Fixed` its `x.wrapping_sub(y)` split (lower part `0..=x`, wrapped part from `2^bits-y`, flow `lanes_split`) and its `simd::splat(c)` value (`lanes_splat`), in `lanes_bound` (check_simd.nika, called from check_core_stmt's `let`); `lanes_below_a_split` proves `select(v.ge(splat(c)), p, v)` at most max(p, min(x, c-1)) for any c at or below the wrapped part's least, resting on what v's operands rest on (#4299 let-mut rule). Issue probe now prints `3 15`; tests simd_lookup_wrapped_flip (known defect first, moved by `--known`) and simd_lookup_wrapped_unparted (NK1298 for c=242, a mask on another vector, a `let mut` difference). ADR-377 D10 gets the 2026-12-21 paragraph. speed.nika: callgrind n 10 at x86-64-v3 (opt 3, one unit, overflow checks off) 273,773,372 Ir before (75.4 a permutation), 249,853,972 after (68.9); same output n 1-11; aarch64 flip loop 19 -> 17 instructions, llvm-mca per two flips neoverse-v2 12.0 = 12.0, cortex-a76 25.0 -> 24.0, neoverse-n1 12.0 = 12.0.
Fixes: #4462
Tests: issue probe `3 15` (fails-before NK1298 on $NIKAIA_OLD, all three lookups of simd_lookup_wrapped_flip refused there); `nikaia test --both-settings --filter simd_lookup` 10 passed, `--filter comptime_simd` 3 passed; lower-std fixpoint stable; cargo clippy -D warnings clean; cargo test -p nikaia-compiler --lib check_simd ok; pre-push green (expectations 981, warnings at census).
Gate: green
Deviation: the decision's condition "c above the lower part's top" is not required: any c at or below the wrapped part's least is proved, bounded by min(x, c-1), since a c at or below x keeps only lanes below c; the test refuses c=242 (above 241), which does not part the lanes; refusing c <= x would refuse correct programs.
Found: none
Needs: none
Changelog: A `simd::select(v.ge(simd::splat(c)), p, v)` with `v = x.wrapping_sub(y)` of proved byte vectors now proves a `lookup`'s index without a mask (ADR-377 D10); fannkuch-redux `speed.nika` drops its flip's `& 15`: 68.9 instructions a permutation at x86-64-v3 (was 75.4).
Issue: complete
Friction: none
Reviewed: 0ea839fcae1e74879cea38565ec2cca4787b39e9858311d0e3199612a6bd5677
Pushed: local 84998f2cc4ecb6bf43340524a89ab72500f7839d
Disk freed: scratch measurement builds removed; target/nikaia-project-tests 1.4G, / 33G free, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvE7rnvP9L6dcuVgGV
Supervisor: 2026-12-21: auto-accepted (Result/Deviation as written)
