Result: done
Files: crates/nikaia-std/src/compiler/check_core_comptime.nika crates/nikaia-std/src/compiler/check_core_stmt.nika crates/nikaia-std/src/compiler/check_reports.nika crates/nikaia-std/src/compiler/check_state.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_core_comptime.rs crates/nikaia-std/src/compiler/lowered/check_core_stmt.rs crates/nikaia-std/src/compiler/lowered/check_reports.rs crates/nikaia-std/src/compiler/lowered/check_state.rs docs/specification/30-nikaia-tooling.md tests/compiler/tests/comptime_has_no_place_to_change.nika tests/compiler/tests/comptime_has_no_place_to_change.stderr tests/compiler/tests/comptime_copy_is_changed_in_place.nika tests/compiler/tests/comptime_copy_is_changed_in_place.stderr tests/compiler/tests/comptime_copy_is_changed_in_place.stdout
Commit: A comptime is a value, not a place: a change to it is NK1139 (ADR-287 D7)
Body: A `comptime` binding now carries `without_mut` of a new kind `CheckKind::Comptime`, so every path that refuses a change to a `let` without `mut` refuses one to a `comptime` too: `raw::address_mut(C[0])` (was NK1343, rustc "temporary value dropped while borrowed"), `C[1] = 7`, `poke(C)` to a `mut` parameter, `for mut x in C` and a function-local `comptime` (the last four compiled and silently changed a temporary copy, rustc only warned). NK1139 is reused, as its spec row already covers `raw::address_mut` of a place the function may not change; the message, note, label and help name the `comptime` and change a copy. `raw::address` (read) of a `comptime` still runs and is pinned by comptime_copy_is_changed_in_place.
Fixes: #3707
Tests: comptime_has_no_place_to_change fails on $NIKAIA_OLD (rustc failed, not a refusal) and passes now; comptime_copy_is_changed_in_place passes before and after; tests/compiler filters raw_address, comptime, for_mut, without_mut, not_mut: 61 passed; clippy clean; pre-push green (expectations 836 tests)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A comptime is a value, not a place. Changing a `comptime` (assigning to it, handing it to a `mut` parameter, `for mut` over it, `raw::address_mut` of it) is refused with NK1139 and a help that changes a copy; `raw::address_mut` of one ended in an internal compiler error (NK1343), and the other forms changed a temporary copy without a word.
Issue: broke I5: the probe does not compile as written (`m.is_null()` is NK1171, no such method on raw::PointerMut, and needs unsafe), so it never reached NK1343; `unsafe { m.read() }` does; rules-gap: the issue named one shape while four more (assignment, mut hand-over, for mut, local comptime) silently changed a copy
Comment: #3707 Built: NK1139 refuses every change to a comptime (ADR-287 D7, which already says a comptime is a value, not a place). ADR-287 D7 also says "nothing may point at it", but `raw::address(C[0])` (read only) compiles and runs today since Rust promotes the const; left as is, open for the owner's empty-map decision.
Friction: none
Disk freed: scratch dir removed; cache target/nikaia-project-tests 1.6G, disk 34G free, no new entry over 100 MB
Reviewed: aa5cf063a56ea7836fb9a6f843e6d273ba2494984d3455a722591128ec83a918
Pushed: local 06c2f960e257024759c8a301193b18435a5dc6cf
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR6czTQ6zGvP8DbqM7M
