Result: done
Files: crates/nikaia-std/src/compiler/check_core_call_on.nika crates/nikaia-std/src/compiler/check_core_args.nika crates/nikaia-std/src/compiler/lowered/check_core_call_on.rs crates/nikaia-std/src/compiler/lowered/check_core_args.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/a_door_over_a_copy_hands_the_value.nika tests/compiler/tests/a_door_over_a_copy_hands_the_value.stdout
Commit: An access door over a value that copies hands its block the value (NK1257)
Body: Probe `fn main() throws { let flag = SharedMut(true); let f = flag.access fn(b) { if b { b } else { false } }; println(f"{f}") }` drew NK1108 "this is a view of a `bool`" on develop (a635a619d); now prints `true` (NK1257: a value that copies is copied at a read). Cause traced: the contracts of `SharedMut::access`/`Locked::access` type the block `fn(ref T) -> R`, and check_core_call_on_described never unviewed it. Fix: for those two keys, when the content is known and copies out (`door_copies_out`), the lambda type is unviewed and `copied_item_params` recorded, so the lowering writes `|&b|`, as `sort_by` does (#1754). door_view_handed_back (check_core_args.nika) no longer marks `door_copies` (the `*b` copy) for such content, only for unknown content, since the parameter is no view any more.
Fixes: #2615
Tests: new tests/compiler/tests/a_door_over_a_copy_hands_the_value (bool, typed bool, typed i64 compared, char, (i64, bool) tuple, text stays a view) failed on $NIKAIA_OLD with NK1108, passes --both-settings on the new binary; `--filter door` 11 passed both settings; the 12 other tests/compiler tests calling `.access` pass; Locked field in a struct probe prints true; lower-std fixpoint clean (only my lowered files changed); cargo fmt clean; clippy see Gate
Gate: green
Deviation: none
Found: `fn main() throws {\n  let n = SharedMut(3)\n  let m = n.access fn(x) { if x > 2 { x + 1 } else { 0 } }\n  println(f"{m}")\n}` (target/fast/nikaia built from a635a619d plus this fix, `nikaia run scripts/probe.nika`) gives NK1343 "Rustc output: mismatched types. Expected reference `&_` found type `{integer}`", also `fn(x) { x == 3 }` gives "can't compare `&{integer}` with `{integer}`" (`fn(x) { x + 1 }` works, `SharedMut[i64]` typed works); should print 4 (the checker accepted it, NK1343 says it is a Nikaia bug; NK1257 copies a number at a read); suspected: `SharedMut(3)` is typed `SharedMut[?]` and its open number is not tracked as an open element (check_core_stmt.nika let `element_at` / `open_elements`), so open_walk_copied_params (check_numbers4.nika) sees `items == null` and writes no `&x` pattern; check: `let n = SharedMut(3); let s: String = n` names `SharedMut[?]`
Needs: none
Changelog: An `access` block over a `bool`, number, `char` or a tuple of them is handed the value itself, so `if b { … }` and `x > 2` work on it (NK1257)
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none (cache 377M, disk 13G free, no new entry over 100 MB)
Reviewed: 2c0b15863440c4bd6a1766ed2eb1039007dae468bd80a8420a9ed10f9c3927d6
Pushed: local 244c1f5b094bf9dfd57d878d9339ad20544c71ae
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
