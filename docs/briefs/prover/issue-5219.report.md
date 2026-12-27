Result: partial, the two tests of *To build* 2 do not exist; the defect itself was already gone on `HEAD` (e337aed916), fixed by e4a42125d7 (the fix for #5521), so I stopped as ordered and committed nothing
Tests: no `nikaia test` run; `nikaia check --bounds` on scratch probes: the issue's probe lists `marks[at]` as proved with `at < marks.len()` derived, and it runs and prints 5; two long enough literals and a method call are proved too; `plain([4, 5], 2)` and a second call `plain([4], 1)` leave it checked, both refused with NK1207
Gate: none, not run, since nothing was changed or staged
Deviation: none
Found: a fixed index into a parameter stays checked though its only caller hands a list long enough, as a literal or a named list, and no claim is derived; cause not looked into, nor whether it is intended: `fn first(marks: ref Vec[i64]) -> i64 { return marks[1] }` called as `let xs = [1, 2]` then `first(xs)` (seen inside a larger probe) gives `marks[1]  checked: a fixed index into a list no fact gives a length: a guard on its length, a precondition (ADR-269 D5) or a found length of the list (ADR-prover-found-facts-v1 D3, D4) would`
Needs: none (decided 2026-12-27: the two tests added by the supervisor, the issue closes with them; asked: close #5219 as fixed by e4a42125d7, or keep it open for its two tests only?)
Changelog: none
Issue: rules-gap (I did not read docs/issues.md, so I name no I-number): the defect was fixed a day after the probe's commit and the issue stayed open; its rule for a literal with a spread has no case, since `[4, ..rest]` is a parse error; its second test, `plain([4, 5], 2)`, is refused with NK1207, so it needs a `.stderr`, which the issue does not say
Owner: none
Comment: #5521, its commit e4a42125d7 also fixed the probe of #5219, a list literal as an argument
Friction: none
Pushed: none
Supervisor: 2026-12-27: accepted, the defect was fixed by e4a42125d7; the two tests are committed, the Found is #5878

> I built nothing for #5219 and committed nothing, because its defect is already gone on `HEAD` (`e337aed916`). My order was to stop in that case.
> 
> **What fixed it:** `e4a42125d7` (2026-12-26, "The bounds prover knows a list's elements through a cast and through a cut handed to a function", the fix for #5521). It landed a day after `8fdeaf41bc`, the commit the issue was probed on. An argument that isn't a name now gets its length from `bounding_extend_count`, called in `bounding_derived_side` (`bounds_walk.nika`). The cause suspected in the issue fits that change.
> 
> **What I checked with `check --bounds`** (`target/fast/nikaia` is the same size as `HEAD`'s saved binary and only predates a merge commit):
> 
> | Calls | `marks[at]` | Derived |
> | :--- | :--- | :--- |
> | `plain([4, 5], 1)` (the issue's probe; also runs and prints 5) | proved | `0 <= at, at <= marks.len(), at < marks.len()` |
> | `plain([4, 5], 1)` and `plain([4, 6, 7], 2)` | proved | same |
> | the same literal passed to a method | proved | same |
> | `plain([4, 5], 2)` | stays checked | without `at < marks.len()` |
> | `plain([4, 5], 1)` and `plain([4], 1)` | stays checked | without `at < marks.len()` |
> 
> - **Out-of-range calls:** the two programs that stay checked are also refused with NK1207, because the call is always out of bounds. The issue's second test therefore needs a `.stderr`, or a call that isn't always out of bounds.
> - **Spread:** the issue's rule about a literal with a spread has nothing to apply to. `[4, ..rest]` is a parse error.
> 
> **What is left:** the issue's own two tests don't exist, and I didn't add them. Existing `.bounds` files already cover the proved case, for example `a_call_handed_back_is_at_most_what_it_is_found_to_be` (`past([5, 6, 7], 2)` derives `d < xs.len()`). You can close #5219 as fixed by `e4a42125d7`, or keep it open for just the two tests.
> 
> **Also noticed:** a fixed index into a parameter stays checked even when the only caller passes a list that is long enough. It happens with a literal and with a named list, so it is a separate gap. I didn't look into the cause or whether it is intended:
> 
> ```nika
> fn first(marks: ref Vec[i64]) -> i64 {
>   return marks[1]
> }
> 
> fn main() throws {
>   let xs = [1, 2]
>   println(f"{first(xs)}")
> }
> ```
> 
> `marks[1]` is reported as `checked: a fixed index into a list no fact gives a length`, and no claim is derived for `first`. I ran it inside a slightly larger program, not on its own.
