Result: done
Files: crates/nikaia-std/src/compiler/check_core_stmt.nika crates/nikaia-std/src/compiler/lowered/check_core_stmt.rs tests/compiler/tests/view_list_moved_at_last_use.nika tests/compiler/tests/view_list_moved_at_last_use.stdout crates/nikaia-std/src/compiler/lowered.rs
Commit: A list of views handed on by value at its last use is not dropped after it
Body: check_core_view_lists_end (check_core_stmt.nika) recorded a view_list_drop after a list's last use even where that statement moves the list (`all.push(args)`, `keep(args)`, `let b = args`), and emit_view_list_drops wrote `all.push(args); ::core::mem::drop(args);`, so rustc said "use of moved value: `args`" (NK1343). The new check_core_stmt_hands_on leaves the drop out when the last use hands the list on by value (an argument not in lent_args, or a `let` of the bare name); ADR-views-v4 D5: the list is moved, not ended. Probe `fn who() -> String { let mut s = String(); s.push_str("hi"); s }` / `fn main() throws { let t = who(); let mut all: Vec[Vec[String]] = []; let args = ["-c", t]; all.push(args); println(all.len()); println(t) }` prints 1 and hi now (NK1343 before). The fix was a draft an earlier, cut run of this issue left in the checkout; this run checked, lowered, built and tested it.
Fixes: #2923
Pushed: local bb9d08421e6d59914ba6762d5f491ce7732e7617
Tests: new view_list_moved_at_last_use (pushed, lent_then_read, bound_again) failed on $NIKAIA_OLD (NK1343 use of moved value: `args`), passes --both-settings on the new binary; --filter view_list 4/4 and --filter list_of_views 6/6 pass; lower_mine fixpoint holds (second run: check_core_stmt.rs same); cargo check and clippy -D warnings of nikaia-std --features compiler clean
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Fixed: a list of views moved at its last use (`all.push(args)`, `let b = args`) is no longer dropped after the move, which rustc refused as NK1343.
Issue: complete
Owner: none
Comment: none
Friction: a scratch probe run before the build was served afterwards from the lowering cache under both binaries (key follows LOWERED_DIGEST in lowered.rs, unchanged until commit.nika writes it, and NIKAIA_LOWER_CACHE_SALT did not bypass it for `run`), so the fixed binary still showed NK1343 until the probe text was changed; commit.nika refused lowered.rs both under Partial: (nothing staged) and Files: (unchanged) when the tree copy held HEAD digest, so the digest pre-push printed was written by hand to let it list the file
Disk freed: none (target/nikaia-project-tests 2.7G, / 8.5G free, no new cache entry over 100 MB)
Reviewed: 446ed12839f3fa0301d912f3a4367232b5607d07ad06f4cd3c818b20d373cbbf
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
