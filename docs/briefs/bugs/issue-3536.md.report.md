Result: done
Files: crates/nikaia-compiler/src/bounds_walk.nika crates/nikaia-compiler/src/bounds_proven.nika crates/nikaia-compiler/src/lowered/bounds_proven.rs crates/nikaia-compiler/src/lowered/bounds_walk.rs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/two_lists_pushed_together_in_an_inner_loop_with_a_break_keep_their_equal_length.nika tests/compiler/tests/two_lists_pushed_together_in_an_inner_loop_with_a_break_keep_their_equal_length.stdout tests/compiler/tests/two_lists_pushed_together_in_an_inner_loop_with_a_break_keep_their_equal_length.bounds
Commit: prover: two lists pushed together in an inner loop a break leaves keep their equal length
Body: bounding_while and bounding_for pushed the pair gaps (`n - n@ <= m - m@`, both ways for lists pushed together) past an inner loop only when no `break` leaves it, so the outer loop lost queue.len() == ways.len() and ways[next] stayed checked. Now the pair gaps of a loop with a `break` are the guesses of their own BoundsTurn frame (bounding_pairs_frame / bounding_pairs_kept), checked at each break, continue and turn end; those every `break` kept are pushed past the loop. The new frame forwards each end to the loop's own frame below (BoundsTurn.forward, bounding_turn_frame), so the invariant rounds still count every way out; without that, proofs_answers.nika's proofs_place_of lost two proofs. A break between the two pushes, or a list pushed alone or twice, stays checked. WALK_VERSION 3.2 -> 3.3 (the walk only proves more).
Fixes: #3536
Pushed: local f811019ffd6a2323ac9f83335d11ee50883aa7bb
Tests: new test two_lists_pushed_together_in_an_inner_loop_with_a_break_keep_their_equal_length (by_for, by_while proved; by_split, a break between the pushes, stays checked) failed on HEAD d8ae053b6's binary (lines 16 and 35 `ways[next]` checked: the length of another list); nikaia test --both-settings --filter two_lists 4/4, --filter break 20/20, --filter pair 24/24; probe matrix of 8 inner-loop bodies (continue, no break, break before/after both pushes proved; unconditional break, break between, one list, two-to-one checked); lower-std fixpoint, no lowered file changed but bounds_walk.rs and the digest; cargo fmt, clippy clean (the crate has no unit tests under `bounds`)
Gate: green
Deviation: none
Found: a correct program left checked: an inner `while j < calls.len() { let c = calls[j]; j += 1; queue.push(c); ways.push(s); break }` inside `while next < queue.len() { s = ways[next]; next += 1; let mut j = 0; ... }` (pub fn by_while(calls: Vec[i64]) -> i64 sync, queue and ways `[0]`) leaves `ways[next]` "checked: the length of another list, which bounds the loop and not this index (#388)" on HEAD+#3536 fix, while the same body with `if c < 0 { break }` first is proved; both lists grow by one in the only turn; suspected: bounds_walk.nika bounding_turn_steps finds no pair when no path reaches the turn's end (check: --bounds-trace on the inner loop line shows no `n - n@ <= m - m@` guess)
Needs: none
Changelog: Bounds: two lists pushed together in an inner `for` or `while` that a `break` leaves keep their equal length in the outer loop, where each `break` keeps it (#3536)
Issue: wrong I7: the loop record (prover_loops.nika loop_inner_while) keeps the equality; bounds_walk.nika bounding_while and bounding_for dropped the pair turn facts past any loop with a `break` (`if !breaks(body, words)`)
Owner: none
Comment: none
Friction: `nikaia fmt` on bounds_walk.nika rewrites 771 lines of HEAD's own file (the brace of a multi-line `if` condition), with HEAD's binary too, so it cannot be run on a changed compiler file without sweeping in a reformat; I reverted to HEAD plus my hunks
Disk freed: none (cache 447M kept, 49G free of 252G; no new cache entry over 100 MB; removed the stray crates/nikaia-compiler/src/target/ a single-file check made)
Reviewed: 3acadadfdb700f415b3b67e85039769082572ec35d61982df250c91378c4caa8
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
