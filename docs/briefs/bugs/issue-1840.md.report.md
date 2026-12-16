Result: partial
Files: crates/nikaia-std/src/compiler/check_core_ops.nika crates/nikaia-std/src/compiler/check_facts.nika crates/nikaia-std/src/compiler/emit_core_flow.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_core_ops.rs crates/nikaia-std/src/compiler/lowered/check_facts.rs crates/nikaia-std/src/compiler/lowered/emit_core_flow.rs crates/nikaia-std/src/compiler/nikaia.proofs crates/nikaia-std/src/runtime/lowered.rs crates/nikaia-std/src/runtime/lowered/hash.rs tests/compiler/tests/a_never_negative_number_divided_by_a_literal_keeps_its_quotient.nika tests/compiler/tests/a_never_negative_number_divided_by_a_literal_keeps_its_quotient.stdout
Commit: Divide a never-negative signed number by a positive literal as its unsigned twin
Body: New CheckFacts.constant_divisions (check_core_ops: a signed / or % by a positive literal, its type); emit_core_flow writes such a site, where EmitWalk::never_negative holds of the dividend (walk-proven counters, their sums and products), as `((X) as u64 / D).cast_signed()` (cast_signed: an `as` at the end would need parentheses beside < and unary -, and unneeded ones fail clippy's unused_parens in runtime/lowered). Same quotient and remainder; a power of two becomes one shift or mask. std's hash.rs `i % 251` is rewritten so. % included with /; x /= 2 left signed.
Part: #1840
Pushed: local f06185fc5a7ff0dcc2a30ce2e88563bb8d7c1b40
Tests: new a_never_negative_number_divided_by_a_literal_keeps_its_quotient --both-settings ok (it also passes on $NIKAIA_OLD, since output is unchanged by design: `nikaia lower` shows `((k) as u64 / 3).cast_signed()` against `k / 3` before); lower-std fixpoint held; clippy -D warnings clean; pre-push green, expectations green (797)
Gate: green
Deviation: the test cannot fail on the unfixed compiler (identical output is the decision's own Done-when); the change shows only in the lowered text, which no tests/compiler sidecar pins
Found: spectral-norm's den gets no unsigned division: `fn den(i: i64, j: i64) -> f64 sync { return ((i + j) * (i + j + 1) / 2 + i + 1) as f64 }`, called only with i = 2 * k, 2 * k + 1 (k in 0..<out.len()) and j likewise, lowers today (HEAD + this commit, target/fast/nikaia lower benches/game/spectral-norm/speed.nika) to `((i + j) * (i + j + 1) / 2 + i + 1) as f64`, and `check --bounds` lists every operation of den "checked: a parameter no precondition bounds, of a function whose body reads no parameter in a shape a claim is proposed for (ADR-prover-found-facts-v1 D11)"; should: derive `0 <= i`, `0 <= j` from the callers so the division is a shift; traced: bounds_derived.nika proposes no claim for a parameter read as a dividend (D11's shapes: comparisons with a length or constant, divisor != 0, an integer step), so widening D11 to propose `0 <= x` for a dividend is a new shape; no decision yet
Needs: supervisor decision
Changelog: Faster division of never-negative numbers: a signed / or % by a positive literal whose dividend the walk finds never negative (a counter, a sum or product of counters) is divided as the unsigned type, one shift or mask for a power of two; the result is the same.
Issue: wrong I3: the probe's benches/game/spectral-norm/main.nika was deleted by b78aa57ed; the program is speed.nika's den, whose parameters no fact bounds; the suspected "emit_core_ops" is no file, the emission is emit_core_flow.nika
Comment: #1840 Built: unsigned / and % by a positive literal where the emitter's never_negative holds (counters, their sums/products). spectral-norm's den still divides signed: its parameters need a D11 claim `0 <= x` derived from the callers, which no decision covers yet.
Friction: none
Disk freed: none; target/nikaia-project-tests 1.9G, / 4.6G free of 252G, no new cache entry over 100 MB
Reviewed: aee72ed52a4efa195e4321452600208bb3c390eacaedab1688dd6d5450b39635
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-12-12: accepted (partial; unsigned division pushed in the release 0.0.1715; the caller-derived bound for den's parameters is filed as #3634 (ready))
