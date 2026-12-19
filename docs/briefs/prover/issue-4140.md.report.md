Result: done
Files: crates/nikaia-compiler/src/bounds_walk.nika crates/nikaia-compiler/src/bounds_report.nika crates/nikaia-compiler/src/bounds_proven.nika crates/nikaia-compiler/src/lowered/bounds_walk.rs crates/nikaia-compiler/src/lowered/bounds_report.rs crates/nikaia-compiler/src/lowered/bounds_proven.rs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia/src/main.rs tests/compiler/tests/bounds_trace_lists_the_asks.nika tests/compiler/tests/bounds_trace_lists_the_asks.stdout
Commit: The bounds walk records its asks and reads its decisions from the record
Body: Each solver question of a walk is put into a record (BoundsWalk.asked: facts assumed by term id, the goal's term id, its answer, whether it was obvious, the earlier asks whose answers the walk had read by then); bounding_put asks or finds the answer and returns the ask's number, bounding_answer is the one function decisions read it through, and the answers cache keeps state + 4 x ask number. `--bounds-trace asks` (FILE:asks or asks) lists the record per line. WALK_VERSION 7.0 -> 7.1 (pre-push walk-version; proofs unchanged).
Fixes: #4140
Tests: new bounds_trace_lists_the_asks (fails on the binary before the change: no ask rows) ok both settings; nikaia test --filter bounds 57 ok; pre-push all green incl. walk-version, expectations 964, area-tests bounds_ prover_; clippy clean; packages/logic `check --bounds --no-cache src/sv_simplex.nika` output byte-identical old vs new (3563 site rows, md5 8e125ea0); callgrind cold same command: new 1,058,277,878,574 Ir, old not finished (stopped by the supervisor after the driver timed out), bounding_record + drop of the record 0.02 % of the new run (2026-12-19, base 689c429130d4)
Gate: green
Deviation: the test's precondition is `assert(0 <= n && n < 8)` at the body's top, not the issue's `requires 0 <= n < 8` (no `requires` in Nikaia: "Expected `{` here, but found `requires`"; ADR-269 D20); the asks print under a new trace mode `asks`, not under every `--bounds-trace`, so the existing trace tests keep their .stdout; `after` names every earlier ask the walk had read before this one (conservative, not the exact dependency)
Found: none
Needs: none
Changelog: Prover: the bounds walk keeps a record of its asks. -- Every question the walk puts to the solver is recorded with the facts it assumed, the goal and the earlier answers it read, and every decision reads its answer from that record; `nikaia check --bounds --bounds-trace asks` lists it. Same sites proved.
Issue: broke I5: the probe `fn f(n: i64) -> i64 requires 0 <= n < 8` is not Nikaia (no `requires`; the precondition is an `assert` at the body's top)
Owner: none
Comment: #4041 the record of a walk's asks is built (#4140): BoundsWalk.asked (BoundsAsk: facts, goal, proved, obvious, at, after), decisions read it via bounding_answer(walk, number); `--bounds-trace asks` prints it
Friction: the first old-binary callgrind of packages/logic sv_simplex (about 1 T Ir) was killed at the 7000 s timeout under CPU contention and had to be run again
Disk freed: none
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfkyvaANYaLDjyWFkZ
Supervisor: 2026-12-19: the builder's run ended before it committed (the old-binary callgrind outlasted the driver's 150 minutes); the recording cost is measured on the new run (0.02 %), the old run was stopped; committed by the supervisor as reported.
Supervisor: 2026-12-19: accepted; the issue's probe is corrected to the assert form (I5), the asks under their own trace mode and the conservative `after` are fine for #4041.
