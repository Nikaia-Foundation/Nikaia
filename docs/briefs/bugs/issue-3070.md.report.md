Result: done
Files: crates/nikaia-std/src/compiler/check_core_call.nika crates/nikaia-std/src/compiler/check_values.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_core_call.rs crates/nikaia-std/src/compiler/lowered/check_values.rs tests/compiler/tests/a_view_option_kept_by_a_std_keeper_is_refused.nika tests/compiler/tests/a_view_option_kept_by_a_std_keeper_is_refused.stderr
Commit: An option of a view kept by a std keeper of options of their own is NK1102, not a rustc error
Body: Reproduced on 71eeb404f (fast build of HEAD): `for b in v { all.push(b) }` over `v: ref Vec[Bytes?]`, the `match e { E::Two { a, b } => all.push(b), else => {} }` form and a user struct `P?` each gave NK1343 "expected enum Option<_>, found reference &Option<_>"; Part I 6.5 says a kept view needs a copy (NK1102), as an own function `keep(all, b)` and `all.push(b ?? Bytes([]))` already refuse it. Cause traced: CheckState::a_view_of_what_does_not_copy (check_values.nika) matched only a bare `Ty::Named { view }`, so `Nullable(view Bytes)` against `Nullable(Bytes)` fell through; it now looks through `T?` on both sides. Both of its refusals (a_view_kept_whole, and the code-call one in check_core_call.nika) now say "points into a `Bytes`" and help `?.clone()` for an option, since `.clone()` on a `T?` is NK1125 (probed: `all.push(b.clone())` NK1125; `all.push(b?.clone())` runs and prints 2 in all three forms).
Fixes: #3070
Tests: new tests/compiler/tests/a_view_option_kept_by_a_std_keeper_is_refused (3 NK1102: for, match, user struct) green --both-settings on the new binary, failed on $NIKAIA_OLD (it was accepted); related: a_view_pushed_into_a_list_for_std_is_refused, code_that_keeps_is_given_its_argument, lent_element_into_tuple, a_lent_tuple_kept_by_a_push_is_refused, --filter nullable (31), --filter option (90) green; lower-std fixpoint holds, cargo fmt, clippy clean; pre-push adr-refs red on develop's tests/compiler/tests/a_map_that_drops_entries_takes_owned_text_beside_views.nika:3 (ADR-282 archived), not in this commit
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Fixed: an option of a view (`Bytes?` lent by a `for` or a `match` over a `ref`) pushed into a `Vec[Bytes?]` is now refused with NK1102 and a `?.clone()` help instead of an internal rustc error (#3070).
Issue: complete
Friction: `nikaia test --filter NAME --bless` writes no `.stderr` for a new test program (prints FAILED, file absent); recorded it with `nikaia check tests/NAME.nika 2> tests/NAME.stderr` from tests/compiler
Disk freed: none (target/nikaia-project-tests 2.7G, / 8.4G free, no new entry over 100 MB)
Reviewed: 6615564424ab5b0e4dad6af10a77ae4d3d75512c51d33d4879044065e6941fc5
Pushed: local 20188942d96159f9c7a757f3a9e21489e37895a3
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
