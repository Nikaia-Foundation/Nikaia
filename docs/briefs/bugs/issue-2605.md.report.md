Result: done
Files: crates/nikaia-compiler/src/check_core_stmt.nika crates/nikaia-compiler/src/check_takes.nika crates/nikaia-compiler/src/lowered/check_core_stmt.rs crates/nikaia-compiler/src/lowered/check_takes.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/walks_a_list_lends_by_a_read_are_not_used_up.nika tests/compiler/tests/walks_a_list_lends_by_a_read_are_not_used_up.stderr
Partial: crates/nikaia-compiler/src/lowered.rs
Commit: checker: a sequence a list's get, first, last or iter() lends is not used up (NK2702)
Body: `let v = ws.first() ?? return; v.count()` (and `ws.get(0)`, `ws.last()`, `for (i, v) in ws.iter().enumerate()`, `for v in ws.iter()`) over `ws = [xs.iter().map(..)]` passed the checker and rustc refused it (NK1343 "cannot move out of `*v`"); ADR-views-v5 D5 (ADR-094 D4 before) lends the element, so it is now NK2702 as `for v in ws` is. Cause traced: the bindings were typed `Seq` all along, but only a `for` over the list place set `CheckLocal.lent`; `check_core_stmt_let` now marks a name bound through a `get`/`first`/`last` past a jump (`got`, `got_by_a_match`) lent when it holds a used-up sequence, and `check_core_stmt_for` marks a binding a lending walk hands (`lent_by_a_call`, `walk_lent`, `parts_of_a_lent_item`, `lent_walks`) lent likewise; `a_sequence_is_taken` says "the list it was read from" for the read. A list of walks stays well typed (`drain()`, `len()`, an unused `first()` still run, same output as before).
Fixes: #2605
Tests: new tests/compiler/tests/walks_a_list_lends_by_a_read_are_not_used_up (4 NK2702) green --both-settings, failed on $NIKAIA_OLD (e6ce298a5) with NK1343; walks_a_list_lends_are_not_used_up green; negative probe (enumerate without walking, unused first(), drain + count) same output as HEAD's binary; lower-std fixpoint clean; clippy -p nikaia-compiler clean; pre-push fmt, adr-refs, version green; expectations 974 passed, 2 red that fail on $NIKAIA_OLD too (red on develop, not this change): a_moving_field_taken_out_of_a_parameter_still_keeps_it, let_moved_read_again
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A sequence a list lends through `get`, `first`, `last` or `iter()` and then walked is refused with NK2702, as `for v in list` already was, instead of failing in rustc (NK1343).
Issue: wrong I7: `view_of_type` (check_types.nika) is not the cause, the views were already typed `Seq` (`let n: bool = ws.first() ?? return` says `Seq[i64] ends sized`); the missing piece was the binding's `lent` mark in `check_core_stmt_let` and `check_core_stmt_for`, so `view_of_type` was left unchanged
Owner: none
Comment: none
Friction: none
Disk freed: none (cache target/nikaia-project-tests 2.1G, disk 36G free, no new entry over 100 MB)
Reviewed: f0f0b53b2052ae5aa85c82250b0244e6150188fea010eb628fd1b4e3479390cb
Pushed: local bc0325dfc039049baf6ba171274a394017245f34
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
