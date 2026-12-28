Result: done
Tests: `a_list_of_literals_is_handed_to_a_function_of_another_file` failed on `$NIKAIA_OLD` with 7 `NK1102` and passes now; on the final build 143 `tests/compiler` programs passed, 0 failed, with `--both-settings` (filters `beside` and the #5156 names, the new test and both #5156 tests included); a wider run of 763 passed, 0 failed (one setting, 2 taken from their last run) was before the last one-line cleanup and not repeated
Gate: green
Deviation: the patch's `handed_beside` is named `handed_whole_beside`, since `bounds_frame.nika` already declares that name (`NK1148`); one `?? continue` of the patch is dropped, since it raised a new `NK1216`; the new comments and test files cite #5408 instead of #5156
Found: the "never used" warning names one function and points at another, on the old binary too: with `used` (called from `main`), `unused_one` and `unused_two` declared in that order in `src/beside.nika`, `nikaia run --project` prints "warning: Function `unused_two` is never used." with `--> /tmp/pk3/src/beside.nika:6:1` and the line `fn unused_one(mut s: Vec[String]) {`, and prints no warning for `unused_one`; cause not looked for
Needs: none
Changelog: A list or a tuple of text literals can be handed whole to a function or a method declared in another file of the package.
Issue: the patch did not build as given: its `handed_beside` clashes with `bounds_frame.nika` (`NK1148`) and its `want ?? continue` raises `NK1216`; I did not read docs/issues.md, so I name no rule number
Owner: none
Comment: none
Friction: a full build and test round ran on the old compiler, because I took the first `lower-std` for a success from its background exit code 0 while its output held the `NK1148` refusal
Pushed: local 4330d7558a667a48f3c324744c444929c585a756
Commit: A list or a tuple of literals handed whole to a function of another file holds text of its own (Fixes #5408)
Files: crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_flow.rs crates/nikaia-compiler/src/lowered/text_tiers.rs crates/nikaia-compiler/src/lowered/text_tiers_write.rs crates/nikaia-compiler/src/text_tiers.nika crates/nikaia-compiler/src/text_tiers_write.nika tests/compiler/nikaia.contracts tests/compiler/nikaia.derived tests/compiler/nikaia.lock tests/compiler/nikaia.proofs tests/compiler/src/literals_beside.nika tests/compiler/src/literals_beside_caller.nika tests/compiler/tests/a_list_of_literals_is_handed_to_a_function_of_another_file.nika tests/compiler/tests/a_list_of_literals_is_handed_to_a_function_of_another_file.stdout

> The issue "A list or a tuple of literals handed whole to a function of another file of the package holds no text of its own" (#5408) is finished. It's committed locally as `4330d7558a` with `Fixes #5408`, not pushed. Nothing is left of its *To build* list.
> 
> **What works now:** you can hand a list or tuple of text literals to a function or method declared in another file of the package. It is built as text of its own, as already happened within one file.
> 
> **How I checked it:**
> - **New test:** `a_list_of_literals_is_handed_to_a_function_of_another_file` failed on the unfixed compiler with 7 `NK1102` errors, one per call. It now prints `abx cdy 1 ef 2 klm 5` under both settings.
> - **Existing tests:** the two tests of #5156 are still green. 763 related `tests/compiler` programs passed before a last one-line cleanup. After it I re-ran 143 of them, and they passed too.
> - **Other shapes:** in a scratch package I also ran an associated function, a generic function, a method of a generic type, a nullable parameter, a list of tuples and an inline literal. All ran correctly, but they are not in the committed test.
> - **Checks:** `lower-std` reached its fixpoint, and clippy, the unproved-site check and `pre-push.nika` are green.
> 
> **Built differently from the issue's patch:**
> - The patch's `handed_beside` is called `handed_whole_beside`, because `bounds_frame.nika` already has a function of that name (`NK1148`).
> - I dropped one `?? continue` that had nothing to replace, because it raised a new `NK1216` warning.
> - The lowered `check_core_flow.rs` changed by one type annotation, as a result of the fix.
> 
> **Also broken, not caused by this change:** the "never used" warning can name one function and point at another. The compiler from before this change does it too. With this in `src/beside.nika`:
> 
> ```nika
> fn used(mut s: Vec[String]) -> i64 {
>   s.push("g")
>   s.len()
> }
> 
> fn unused_one(mut s: Vec[String]) {
>   s.push("a")
> }
> 
> fn unused_two(t: Vec[String]) -> i64 {
>   t.len()
> }
> ```
> 
> and this in `src/main.nika`:
> 
> ```nika
> fn main() throws {
>   let mut s: Vec[String] = []
>   println(f"{used(s)}")
> }
> ```
> 
> `nikaia run --project` says `unused_two` is never used but points at line 6, which is `unused_one`. It doesn't warn about `unused_one` at all. I didn't look for the cause.
Supervisor: 2026-12-28: auto-accepted (Result/Deviation as written)
