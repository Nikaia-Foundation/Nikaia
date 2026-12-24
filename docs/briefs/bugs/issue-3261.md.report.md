Result: done
Files: crates/nikaia-std/src/compiler/bounds_body.nika crates/nikaia-std/src/compiler/bounds_walk.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/bounds_body.rs crates/nikaia-std/src/compiler/lowered/bounds_walk.rs crates/nikaia-std/src/compiler/nikaia.proofs tests/compiler/tests/a_while_local_that_takes_only_the_counters_values_follows_it.nika tests/compiler/tests/a_while_local_that_takes_only_the_counters_values_follows_it.stdout tests/compiler/tests/a_while_local_that_takes_only_the_counters_values_follows_it.bounds
Commit: Bounds: a while-loop local set only from its counter follows it, as a for binding's follower does
Body: bounding_while now finds followers (bounds_walk.nika bounding_while_followers): a changed int local that is set only to the counter (follows_only_counter in bounds_body.nika), below it at entry, in a loop whose counter grows by exactly 1 in its last statement only. It keeps x >= its entry value and x < counter in the body, and x < end after the loop (breaks too) when that held at entry; bounding_counter_end comes out of bounding_counter_below. Probes: the issue's shape, a guarded min and a break are proved; a set after the step, a non-below entry value and a continue stay checked.
Fixes: #3261
Tests: new a_while_local_that_takes_only_the_counters_values_follows_it (both settings) green; on HEAD's 2d12decf9 binary it FAILED (xs[p] checked on lines 14, 21, 25, 39); lower-std fixpoint holds; clippy, cargo fmt and pre-push green
Gate: green
Deviation: none
Changelog: Bounds: a while-loop local set only to the loop's counter (p = t) now follows the counter, as one does in a for loop (ADR-361 D13), so xs[p] is proved inside and after the loop
Issue: wrong I7: the traced cause (bounding_followers is called only from bounding_for) was half of it; follows_only's rebinds check also counts the counter's own t += 1 as rebinding it, so the while form needed its own follows_only_counter
Comment: #3261 packages/logic/src/sv_simplex.nika 1672, 1680, 1682 prove with check --bounds --bounds-trace 1672 (which runs the search); a plain check --bounds still prints them checked until the logic package's nikaia.proofs is regenerated with the new entries
Disk freed: none; target/nikaia-project-tests 1.9G, / 7.6G free, no new cache entry over 100 MB
Friction: --bless does not write a test's .bounds file; it was written by hand from check --bounds output, with the "- written without their check" suffix cut from the header
Reviewed: 15569a6f97ef61c51ba1a4e217b354a58f09d8107277791075c8e4fcb014ed0b
Pushed: local 6d8ce303f37f25ec8d7a6d5ef27bc2f296f265db
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
