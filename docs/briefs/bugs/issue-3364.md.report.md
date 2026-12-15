Result: done
Files: crates/nikaia-std/src/compiler/prover_loops.nika crates/nikaia-std/src/compiler/lowered/prover_loops.rs crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/nikaia.proofs tests/compiler/tests/two_lists_pushed_together_in_an_inner_loop_keep_their_equal_length.nika tests/compiler/tests/two_lists_pushed_together_in_an_inner_loop_keep_their_equal_length.stdout tests/compiler/tests/two_lists_pushed_together_in_an_inner_loop_keep_their_equal_length.bounds
Commit: prover: two lists pushed together in an inner for or while keep their equal length in the outer loop
Body: loop_block walked over an inner while/for by forgetting every list length it changes. Now an inner while, and an inner for without a handler, is walked by loop_inner_while: the head forgets the assigned names and the lengths, a for's bindings are unread, and the head is a next path. loop_inner_facts adds `a~head - a == b~head - b` for two lengths whose per-turn deltas are equal and not all zero. loop_alike (loop_candidates) proposes `x - 1 == y - 1`-style equalities for two unsteady state names whose steps are equal or both non-constant on every turn, origin "closed forms", which D4 proves or drops. Soundness negatives (one list pushed twice, a continue or break between the pushes, a conditional push) stay checked.
Fixes: #3364
Tests: new test two_lists_pushed_together_in_an_inner_loop_keep_their_equal_length (for and while forms): green at both settings; on the unfixed binary target/bins/f260cac6f751 it failed (7 indexes, 5 proved; ways[next] checked at lines 13 and 32, #388). nikaia test --filter loop: 121 passed. lower-std fixpoint stable (lowered diff md5 equal before and after rebuild). cargo fmt, pre-push green. No Rust changed by hand, so no clippy.
Gate: green
Deviation: none
Found: An inner loop with `if c < 0 { break }` before both `queue.push(c)` and `ways.push(s)` (the issue's probe with `break` in place of `continue`) still leaves `ways[next]` checked, "the length of another list, which bounds the loop and not this index (#388)", on both target/bins/f260cac6f751 and on this fix. `loop_alike` proposes `queue.len() - 1 == ways.len() - 1`, and loop_inner_facts keeps `ways.len()~h - ways.len() == queue.len()~h - queue.len()`, yet D4 does not prove the candidate. Suspected: the break exit of the inner walk in loop_inner_while (prover_loops.nika) gives no paths that carry the equal-delta fact to the outer turn. To settle it, run check --bounds-trace 13 on that probe.
Needs: none
Changelog: Two lists pushed together inside an inner `for` or `while` now keep their equal length in the outer loop, so an index guarded by one list's length is proved in the other (ADR-prover-found-facts-v1 D4).
Issue: complete
Owner: none
Comment: none
Friction: `nikaia test --project tests/compiler` run from inside tests/compiler fails every .bounds test with a cargo "cyclic package dependency" (program_test depends on itself through compiler_tests); run from the repo root it works. Also, `--bless` writes .stdout but not .bounds, and target/bins/<HEAD> was built from the shared dirty tree, so it is no unfixed baseline.
Disk freed: none (cache 1.5G kept, 5.5G free of 252G; no new cache entry over 100 MB)
Reviewed: eb888ee25b5848fbd0c568318618d894f45272fc2c8807e322ee640654c90f69
Pushed: local 47d8b3306dad97b61c1ad9cbed0123d23ebdeaf1
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
