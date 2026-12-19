Result: done
Files: crates/nikaia-std/src/compiler/bounds_walk.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/bounds_walk.rs tests/compiler/tests/a_counter_stepped_by_eight_proves_the_reads_of_its_block.bounds tests/compiler/tests/a_counter_stepped_by_eight_proves_the_reads_of_its_block.nika tests/compiler/tests/a_counter_stepped_by_eight_proves_the_reads_of_its_block.stdout tests/compiler/tests/a_counter_stepped_by_four_past_a_length_no_multiple_keeps_its_check.bounds tests/compiler/tests/a_counter_stepped_by_four_past_a_length_no_multiple_keeps_its_check.nika tests/compiler/tests/a_counter_stepped_by_four_past_a_length_no_multiple_keeps_its_check.stdout crates/nikaia-std/src/compiler/nikaia.proofs crates/nikaia-std/src/runtime/nikaia.proofs
Commit: bounds walk: a `while` counter stepped by a constant k > 1 counts the turns
Body: `bounding_while` (bounds_walk.nika) now takes the counter the condition compares, when every path of a turn adds the same constant k > 1 to it, as the loop's turn counter and offers `k * turns <= t - t@ <= k * turns` with `turns >= 0` at each head and past a loop without `break` (ADR-361 D5 item 1's closed form, D13); the integer solver rounds `8 * turns < 64` down, so `t <= 56` and `k[t + 7]` is proved. Before, a k > 1 counter counted the turns only where the body calls a function that appends (#3126). The `t % k == c % k` candidate the issue names follows from this closed form, so no `%` guess was added. Std's `nikaia.proofs` (compiler, runtime) re-recorded by lower-std. Note: the still-checked `k[t + 3]` of the 30-element test keeps the reason "no bound tied to its turns", which bounds_reasons.nika `counter` gives by syntax; it now has such a bound, just not enough.
Fixes: #3009
Tests: new tests/compiler/tests/a_counter_stepped_by_eight_proves_the_reads_of_its_block (2 indexes, 2 proved; failed on $NIKAIA_OLD, 1 proved) and a_counter_stepped_by_four_past_a_length_no_multiple_keeps_its_check (k[t + 3] stays checked), both --both-settings ok; nikaia test --filter counter/while/loop/turn/step: 35/21/103/83/34 passed; lower-std fixpoint clean; pre-push green
Gate: green
Deviation: To build item 1 is built as ADR-361 D5 item 1's closed form `t - t@ == k * turns` with a turn count, not as a separate `t % k == c % k` guess: it implies the residue for any start and needs no new term kind
Found: none
Needs: none
Changelog: Bounds: a `while` counter stepped by a constant (`t += 8` under `t < 64`) is bounded by its turns, so block-wise reads `k[t + 7]` are proved (#3009).
Issue: complete
Friction: none
Disk freed: none (target/nikaia-project-tests 1.4G, / 20G free; no new cache entry over 100 MB)
Reviewed: f5854d3436fbd743bad371b03cf71b6afeee103b1d55f76d22c6087b30ebe2e8
Pushed: local ac6368a6f8a65eb407ab5b2919ec80e6a135f026
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwk9ubq9teP7QCErff
Supervisor: 2026-12-06: auto-accepted (Result/Deviation as written)
