Result: done
Files: crates/nikaia-std/src/compiler/check_core_call.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_core_call.rs tests/compiler/tests/a_method_called_by_its_path_is_refused.nika tests/compiler/tests/a_method_called_by_its_path_is_refused.stderr
Commit: A method called by its path is refused (NK1101), naming x.m()
Body: check_core_call refuses a path call (`T::m(x)`, `T::m()`) of a callee whose signature takes `self` before the count check, in the new check_core_call_a_method_by_its_path: NK1101 "`P::get` is a method: it's called on a value, not by its path.", note the declaration, help "Write `p.get()`." (first argument as the receiver, the rest as arguments) or "Call it on a `P`: `value.get()`." with no argument. Associated functions without `self` are untouched (the branch asks Signature::takes_a_receiver). Method calls go through check_core_call_on and never reach this branch.
Fixes: #2336
Tests: new tests/compiler a_method_called_by_its_path_is_refused (4 NK1101 rows, both settings ok; FAILED on the before binary); the 4 tests/compiler programs whose .stderr holds NK1101 pass; the probe's `P::get()` under `nikaia run` stops at NK1101, no NK1343; lower-std fixpoint clean; cargo clippy --all-targets -D warnings clean; pre-push green
Gate: green
Deviation: help for a first argument the checker cannot write (a struct literal `P { x: 3 }`, a call `fs::scratch()`) reads "Put the first argument before `.get`: `value.get()`." instead of "Write `P { x: 3 }.get()`.": the checker has no source text, only check_walked_written (literals and names, `…` for the rest); a name or literal is written as the issue asks (`Write `p.get()`.`, `Write `"abc".len()`.`)
Found: none
Needs: none
Changelog: A method called by its path (`T::m(x)`, `T::m()`) is refused with NK1101 naming `x.m()`, instead of a wrong argument count or a rustc error
Issue: wrong I7: the cause is not in check_arguments; a path call reaches check_core_call (Expr::Call) and the count check there only drops `self` through call_arguments, so the fix sits in check_core_call before check_core_call_described; broke I5: the expected help `Write `P { x: 3 }.get()`.` needs the argument's source text, which the checker does not have
Friction: none
Disk freed: none; target/nikaia-project-tests 2.5G, / 5.1G free; new entries over 100 MB: rust-library-splice/58528f7a 766 MB, rust-library-user/58528f7a 825 MB (from the accidental full run)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
Reviewed: d14b1e34c8e18a7026addd1e5b4eb0c37db9007374499c3bd7071f1214647e15
Pushed: local a23496176a9f80d5f4c41de3b4b410ed5dda2639
Supervisor: 2026-11-20: auto-accepted (Result/Deviation as written)
