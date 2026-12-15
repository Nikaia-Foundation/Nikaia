Result: done
Files: crates/nikaia-std/src/compiler/check_core_call_on.nika crates/nikaia-std/src/compiler/check_core_method.nika crates/nikaia-std/src/compiler/check_numbers4.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_core_call_on.rs crates/nikaia-std/src/compiler/lowered/check_core_method.rs crates/nikaia-std/src/compiler/lowered/check_numbers4.rs tests/compiler/tests/hull_access_open_number.nika tests/compiler/tests/hull_access_open_number.stdout
Commit: An access door over an open number hands its block the number
Body: Reproduced on develop 962e55177: `let n = SharedMut(3); n.access fn(x) { if x > 2 { x + 1 } else { 0 } }` and `fn(x) { x == 3 }` were rustc NK1343 (also Locked(3), SharedMut(k) of an open k); `let v = SharedMut([5, 6]); v.access fn(l) { l[0] + 1 }` was NK1343 "cannot move out of a shared reference" (the #2689 open element made open_items_named hand the list as an item, so `|&l|`). Traced cause: check_core_call_on_door_copies (check_core_call_on.nika, #2615) left out content `?`, the open number a hull holds (`open_hulls`, #2690), so the block's `x` stayed a `&{integer}`. Fix: the door rule also covers an open hull (new CheckState::an_open_hull, check_numbers4.nika), so the block gets the value and the lowering writes `|&x|`; check_core_method skips the #1454 `*` mark for such a door (the parameter is no view); open_items_named hands no items for a hull of a list. Now prints 4 / true / 14 / 3 / 6 (ADR-285 D23: the number is a number; NK1257 copies it at a read). access_all over open hulls keeps its view and `*`, unchanged.
Fixes: #2920
Tests: new tests/compiler/tests/hull_access_open_number (--both-settings) green, failed on $NIKAIA_OLD (rustc mismatched types / can't compare `&{integer}`); green: access_hands_back_its_view, a_door_over_a_copy_hands_the_value, hull_of_open_numbers, a_hull_of_an_open_number_is_typed_by_its_read, a_read_of_a_hull_of_an_open_number_is_a_number and every tests/compiler test naming `.access`/`access_all`; lower-std fixpoint stable; clippy clean; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: An `access` block over a lock of an open number gets the number itself: `let n = SharedMut(3); n.access fn(x) { x == 3 }` (also `if x > 2 { … }`, `Locked(3)`) and `SharedMut([5, 6]).access fn(l) { l[0] + 1 }` run instead of stopping at an internal compiler error from rustc.
Issue: complete
Owner: none
Comment: none
Friction: lower-std rewrote crates/nikaia-std/src/compiler/nikaia.proofs, dropping about 29,000 proof lines on an incremental run; HEAD's copy put back, not committed
Disk freed: none (target/nikaia-project-tests 2.7G, / 11G free, no new entry over 100 MB)
Reviewed: eba7830fdb53b8d109f43c2f3ae49a73bfe961235172d6f1d4f085f56fbf43a4
Pushed: local dab5a13a73fc91cf7472b8c3c1c109c767d6a2bd
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
