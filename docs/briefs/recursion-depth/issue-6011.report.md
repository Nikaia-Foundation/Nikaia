Result: done
Tests: the new `stack_report_a_field_name_of_two_types` had `walk` E on the unfixed compiler and passes now, moved into `tests/` by `nikaia test --known`; `nikaia test --both-settings` with filters `stack_report` and `terminates`: 10 passed, 0 failed; `check --stack` over all of `packages/` before and after: only yaml's `walk` changed class, E to D (the old binary's run on `packages/logic` was cut off at my 100 s limit, what it had printed matches)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: `nikaia check --stack` finds the measure of a recursion that changes a field whose name another type also has, where it said "no measure found" before.
Issue: broke I7: the Found named only `leaf_event` as the trigger and no cause; it is `s.value = ""` in `taken_text`, and it shows only where two parts of one entry are walked in turn, which is why the small copies were all D
Owner: none
Comment: none
Friction: the wait for the build cycle, and a first small copy that came out D because it walked only one part of each entry
Pushed: local 7be0bfb2cd133925c169640f547370f0cf61ee09
Commit: A field put into is looked up on the struct it is read from (Fixes #6011)
Files: tests/compiler/tests/known/stack_report_a_field_name_of_two_types.nika tests/compiler/tests/known/stack_report_a_field_name_of_two_types.stdout crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/recursion_parts.rs crates/nikaia-compiler/src/recursion_parts.nika tests/compiler/tests/stack_report_a_field_name_of_two_types.nika tests/compiler/tests/stack_report_a_field_name_of_two_types.stdout

> yaml's `walk` is now class D in `check --stack`: "linear: each way round goes a struct or a variant deeper into `n`, a `Node`". Nothing is left to build on #6011. The fix is committed locally with `Fixes #6011` (`7be0bfb2cd`) and not pushed.
> 
> **Cause:** the defect was still there on today's `HEAD`, and `leaf_event` only led to it.
> - `leaf_event` calls `taken_text`, which does `s.value = ""` on a `Scalar`.
> - To see what that assignment puts in, the recursion analysis looked at every type with a field called `value`. `Entry.value` is a `Node`, so a text looked like an unknown node put into the tree.
> - It only shows when two parts of one entry are walked in turn: `walk(e.key)` may then have changed `e` before `walk(e.value)`. My first small copy walked only one part of each entry and came out D, which is probably why the earlier copies did too.
> 
> **Fix:** the checker already records which struct each field is read from. `recursion_parts.nika` now looks the field up on that struct, and falls back to every type only where the checker doesn't say. It is all Nikaia; the only Rust changed is the lowered output.
> 
> **How I checked it:**
> - **New test:** `stack_report_a_field_name_of_two_types` was committed first as a known defect, with `walk` coming out E on the old compiler. `nikaia test --known` then moved it into `tests/`. It also has two shapes that really put a node in, and those stay E.
> - **Existing tests:** all 10 `stack_report*` and `terminates*` tests pass under both settings. Clippy, pre-push (including 1455 expectation tests) and the check for unproved sites are green.
> - **All packages, before and after:** `walk` is the only function whose class changed. The old compiler's run on `packages/logic` was cut off at my 100-second limit; what it had printed by then matches the new output.
> 
> **Still E in yaml:** `read` (`src/main.nika:2426`) is now yaml's only E function. It calls itself on `input[0..<b]`, and nothing the analysis sees shows that `b` is smaller than the input's length. I did not look into whether that is a defect.
