Result: done
Files: crates/nikaia-std/src/compiler/check_core_stmt.nika crates/nikaia-std/src/compiler/check_crossings.nika crates/nikaia-std/src/compiler/check_state.nika crates/nikaia-std/src/compiler/check_takes.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_core_stmt.rs crates/nikaia-std/src/compiler/lowered/check_crossings.rs crates/nikaia-std/src/compiler/lowered/check_state.rs crates/nikaia-std/src/compiler/lowered/check_takes.rs crates/nikaia-std/src/compiler/nikaia.proofs tests/compiler/tests/a_failing_cleanup_pushed_into_a_list_handed_back.nika tests/compiler/tests/a_failing_cleanup_pushed_into_a_list_handed_back.stdout tests/compiler/tests/a_failing_cleanup_pushed_into_a_list_left_to_the_block_end_is_nk2605.nika tests/compiler/tests/a_failing_cleanup_pushed_into_a_list_left_to_the_block_end_is_nk2605.stderr
Commit: A value with a failing cleanup handed on into a list is no longer NK2605; the list holding it answers for the cleanup
Body: Traced in check_takes.nika closed_by_hand: a held NK2605 is now dropped by any taking (push, move, kept parameter), not only by `close`, because the value now dies wherever its new owner dies (ADR-297 D2). The holder then answers for the cleanup. In check_core_stmt.nika a `let` with a written type (`let mut all: Vec[Res] = []`) checks the written type's cleanup instead of the open literal's type. In check_crossings.nika a `let` whose type is still open (`Vec()`) is held as an open holder, and its cleanup is asked again at its block's end (check_crossings_open_holders_typed). So a list left to the block end is refused at `all`, and handed back it builds. Before this fix those lists were silently accepted (a false accept).
Fixes: #3048
Tests: both new tests failed on $NIKAIA_OLD (NK2605 at `r`/`f` instead of building, and instead of naming `all`) and pass with --both-settings; tests/compiler --filter cleanup --both-settings 19 passed 0 failed; pre-push adr-refs red only on two files not mine (view_changes.nika and a_list_keeping_a_lent_field_views_its_source.nika cite ADR-views-v4 D37, absent); lower-std clean and its fixpoint stable
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Failing cleanups follow the value: one pushed into a list or handed to a kept parameter is no longer NK2605 where it was made; the list that holds it is checked at its own end, also when its type was still open at the `let`
Issue: complete; the cause the issue names (the hand-on not settling the held refusal) was right, and the holder side (written and open `let` types) had to be built with it
Friction: none
Disk freed: none (cache 2.7G kept, / 8.1G free of 252G; no new entry over 100 MB)
Reviewed: 0f5f9032379b7b0d3e5033018bf1a0af34d2d8d96ddf19ffabd0300e14677320
Pushed: local 2b2bffe269087522ebc2fff9a3b495c0e4882c32
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
