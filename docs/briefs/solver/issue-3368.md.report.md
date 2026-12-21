Result: done
Files: crates/nikaia-std/src/compiler/bounds_walk.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/bounds_walk.rs crates/nikaia-std/src/compiler/nikaia.proofs tests/compiler/tests/a_counter_set_to_a_calls_linear_result_keeps_growing.nika tests/compiler/tests/a_counter_set_to_a_calls_linear_result_keeps_growing.stdout tests/compiler/tests/a_counter_set_to_a_calls_linear_result_keeps_growing.bounds
Commit: A counter set to a call's linear result keeps growing and its bound past the if
Fixes: #3368
Body: Traced cause, three gaps in bounds_walk.nika: (1) `bounding_assign` took `growing` counters as raised only by `+=`/`n = n + d` or a non-linear call's D8 relation; `closing(xs, j)` (body `at + 1`) is a linear term `result#1`, so neither ran and `j` lost `j >= 0`; now `n = v` grows where `v >= n` is proved. (2) The linear-assign path renamed the callee's axiom `result#1 == j + 1` to `was#N` without tying `was#N` to the old value `j#k`, as `bounding_shift` does; the link is now pushed. (3) `bounding_hull_join` keeps `a <= b` of one end's `a < b` where the other end proves only that, so past `if s == 0 { j = closing(xs, j) }` `j <= xs.len()` holds and `j += 1` is proved. Probe (issue's `scan`) before: `9 xs[j] checked`, `13 j += 1 checked`; after: both `proved`. Still checked (other shapes, not this issue's): `j = closing(xs, j + 1)` (needs `j <= xs.len() + 1` past the if) and `j = skip(xs, j)` with a loop body (D8 finds no `result <= xs.len()` relation for the overflow goal): `j += 1` checked, `xs[j]` proved in both.
Pushed: local 9437ae806c5b247f2801597a9c0247bfd89658a6
Tests: new a_counter_set_to_a_calls_linear_result_keeps_growing (.bounds/.stdout) failed on $NIKAIA_OLD (xs[j], j += 1 checked), green now; nikaia test --filter counter 39, grow 29, join 58, branch 19, _if_ 22, hull 5, loop 131, call 234 all ok; lower-std fixpoint (second build compiled nothing); clippy clean; pre-push green (expectations 859)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Prover: a loop counter set to a call's result the callee proves at least the counter (`j = closing(xs, j)`) keeps its start and its bound past the `if`, so its index and `+= 1` lose their checks (#3368).
Issue: broke I7: the Found named no cause; the real cause was three gaps in bounds_walk.nika (linear call results skipped the growth check, the callee axiom lost its tie to the old value, the if-join had no loose hull of a strict bound)
Owner: none
Comment: none
Friction: none
Disk freed: none (cache target/nikaia-project-tests 1.3G, disk 32G free, no new entry over 100 MB)
Reviewed: 9fd7a54e3421630655a4cc561db3864c0cafb99665fedfcb388ed732f25a553f
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwk9ubq9teP7QCErff
