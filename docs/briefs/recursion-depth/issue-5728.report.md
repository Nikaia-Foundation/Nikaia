Result: done
Tests: `nikaia test --both-settings --project tests/compiler` over 115 name filters from tests with NK2105/2108/2702/2101/2605 expectations plus `given`, `taken`, `handed`, `assigned`, `a_local`: 570 passed, 0 failed, 271 of them taken from their last run; both new tests pass; the issue's probe prints 2; the compiler from before the change refuses a copy of the new accepted test with eight NK2105 and one NK2108
Gate: green
Deviation: NK2108 follows the same rule, because it had the same comparison, so `p.a = if p.b > 0 { grow(p.a, 2) } else { grow(p.a, 3) }` on a `mut p` parameter is now accepted; the accepted test also has a `.stderr`, which holds the "Unnecessary braces around assigned value" warning for `v = { grow(v, 2) }`; everything is one commit, not one per step
Found: `{ v = fails(v) } catch { println(v.len()) }`, where `fails` throws and keeps its argument, gives `error[NK1343]: Internal compiler error.` instead of NK2105; the same before this change, cause not looked for
Found: `v = fails(v) catch { println(v.len()) [] }` gives `error[NK1343]: Internal compiler error.` instead of NK2105; the same before this change, cause not looked for
Found: `while true { let w = grow(v, 2) if w.len() > 1 { break } v = w }` followed by `println(v.len())`, and the same with `continue` for `break`, gives NK1343 instead of NK2105; the same before this change, cause not looked for
Needs: none
Changelog: A local may be given a new value by an `if`, a block or a `match` arm that hands its old value on, `v = if c { f(v) } else { g(v) }`, and is no longer refused with NK2105 when it is read afterwards.
Issue: complete
Owner: none
Comment: none
Friction: the unproved-arithmetic count was checked only after the full test round, so three `+ 1`s in the checker cost one more build and test round
Pushed: local 052cbd795986b87044e74de90eead239032db1cb
Commit: An assignment gives a local back what its own value took (Fixes #5728)
Files: crates/nikaia-compiler/src/check_core_flow.nika crates/nikaia-compiler/src/check_core_stmt.nika crates/nikaia-compiler/src/check_state.nika crates/nikaia-compiler/src/check_takes.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_flow.rs crates/nikaia-compiler/src/lowered/check_core_stmt.rs crates/nikaia-compiler/src/lowered/check_state.rs crates/nikaia-compiler/src/lowered/check_takes.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_local_an_assignment_does_not_give_back_is_gone.nika tests/compiler/tests/a_local_an_assignment_does_not_give_back_is_gone.stderr tests/compiler/tests/a_local_given_a_new_value_by_an_if_that_takes_the_old_one.nika tests/compiler/tests/a_local_given_a_new_value_by_an_if_that_takes_the_old_one.stderr tests/compiler/tests/a_local_given_a_new_value_by_an_if_that_takes_the_old_one.stdout

> "A local given a new value by an `if` or a block that hands the old one on counts as given away (NK2105)" (#5728) is finished. It is one local commit, `052cbd7959`, with `Fixes #5728`, not pushed.
> 
> **What works now.** These forms compile and run:
> - `v = if c { grow(v, 2) } else { grow(v, 3) }`
> - `v = { grow(v, 2) }`
> - an enum rebuilt in a loop, `t = if … { Tree::Node(t, …) } else { … }`
> 
> The checker only counted what was taken after the assignment's first byte, and a taking inside a branch starts later than that. A plain `=` now gives back what its own value took, for everything read after it.
> 
> It gives nothing back where the write is skipped. These stay NK2105:
> - another local is assigned
> - the local is read inside the value
> - the local is read past a `break`
> - the local is read in the turn after a `continue`
> - the local is read in a `catch` handler after a failure
> 
> **How I checked it**
> - **Accepted forms:** the issue's probe prints its result. The new test `a_local_given_a_new_value_by_an_if_that_takes_the_old_one` passes, and the compiler from before the change refuses it with eight NK2105 and one NK2108.
> - **Refused forms:** `a_local_an_assignment_does_not_give_back_is_gone` holds the five cases above.
> - **Related tests:** 570 passed under both settings, none failed; 271 of those were taken from their last run.
> - **Other checks:** clippy, the pre-push checks and the count of unproved arithmetic are green.
> 
> **Built beyond the issue**
> - NK2108 had the same comparison, so it follows the same rule. `p.a = if p.b > 0 { grow(p.a, 2) } else { grow(p.a, 3) }` on a `mut p` parameter is now accepted.
> - The accepted test also has a `.stderr`, which holds only the "Unnecessary braces" warning for `v = { grow(v, 2) }`.
> 
> **Still refused, as before:** the same form on a whole `mut` parameter (`v = if … { grow(v, 2) } …`) or on a list element (`w[0] = if … { grow(w[0], 2) } …`) gives NK1131.
> 
> **Also broken, not caused by this change.** These give NK1343 (internal compiler error) where NK2105 is expected, and did so before; I did not look for the cause. `fails` is a throwing function that keeps its argument.
> 
> Found: a read in the handler after a direct assignment that failed:
> ```
> { v = fails(v) } catch { println(v.len()) }
> v = fails(v) catch { println(v.len()) [] }
> ```
> 
> Found: a `break` between the taking and a separate write, and the same with `continue`:
> ```
> while true {
>   let w = grow(v, 2)
>   if w.len() > 1 { break }
>   v = w
> }
> println(v.len())
> ```
Supervisor: 2026-12-28: auto-accepted (Result/Deviation as written)
