Result: partial: the slowness is already fixed on develop (measured below); the item left is the test that pins it, which needs a counter the compiler does not have (Needs)
Files: none
Commit: none
Body: Measured at HEAD 2b0fe71f1 ("A tuple of views kept by a push of owned tuples is refused"), target/fast built from HEAD. Cold `nikaia build` of a `git archive HEAD packages/logic` copy took 9.96 s wall (17.6 s user). With temporary env-gated timing in `nikaia::bounds::proven_traced` (crates/nikaia/src/bounds.rs, removed afterwards, nothing committed), bounds_proven costs per unit: sv_simplex 0.98 s (13,245 asks, 0.55 s of them in the solver; pivot 392 asks, row_gcd 336, gomory_gmi 323), sv_sat 3.69 s (49,549 asks, 1.70 s in the solver), sv_elim 2.00 s; every other unit under 1 s. The issue said 28 s and 13 s, with pivot near 5,000 asks. The fix landed under #2396 and #2464: "bounds: keep what each method's check of the found rules failed across the walk's rounds (#2396)" (d10edda58, which its message says took sv_simplex from about 28 s to 11 s), then "bounds: keep each method's rule check until a field bound its walk read changes (#2396)", "bounds: key each method's rule check on the summaries its calls on self read, not on the owner (#2396)", "bounds_returns walks a body again only when what it reads changed" and "bounds walk: a rule check asks no goal through a loop" (Fixes #2464).
Fixes: none
Pushed: none
Tests: none run: nothing changed; only the measurement above (cold build of the logic copy, plus a per-unit bounds_proven timing on a temporary build, since put back and rebuilt to HEAD)
Gate: green
Deviation: the pinning test (Done when: "a test pins it") was not built: what got faster is the bounds walk's repeated rule-check walks, and no output, NK code, `nikaia.proofs` entry, `NIKAIA_DUMP_QUERIES` file (it holds each distinct question once) or `NIKAIA_PROVER_COUNTS` field counts those walks, so any test would compare wall time, and that is flaky
Found: none
Needs: supervisor decision: how to pin a cost fix in the bounds walk: e.g. a rule-check walk count or a per-function ask count added to `NIKAIA_PROVER_COUNTS` (bounds_proven's result, printed by main.rs `prover_counts`), with a test that bounds it on a small program; or close #2387 on the measurement above with no pin
Changelog: none
Issue: wrong I7: there is no per-function ask budget in bounds_*.nika (grep for budget/5000/most_asks finds none); the cost came from rule checks walked again in every round, which the #2396 memo removed; broke I13: a performance Found gives no deterministic check, so "a test pins it" has nothing to compare except wall time
Owner: none
Comment: #2396 measured today at 2b0fe71f1: bounds_proven on packages/logic's sv_simplex unit takes 0.98 s (13,245 asks) and sv_sat 3.69 s, down from #2387's 28 s and 13 s
Friction: the per-unit cost of bounds_proven can only be measured by editing crates/nikaia/src/bounds.rs and rebuilding (50 s each way): `NIKAIA_LOWER_TIMES` covers lower-std's passes, not a project build's bounds walk per file
Disk freed: scratch logic copy's target removed; target/nikaia-project-tests 1.8G; / 18G free of 252G
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-11-22: accepted as partial; the slowness is fixed on develop by #2396 and #2464, the pinning counter and test are filed as #2757 (decision).
