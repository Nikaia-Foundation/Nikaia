Result: done
Tests: new test `a_build_time_run_leaves_out_a_directory_of_foreign_functions` failed on `$NIKAIA_OLD` (extra line `pub mod native {`) and passes on the fixed build, moved into `tests/` by `nikaia test --known`; `nikaia test --both-settings` with filters build_time, comptime, extern, foreign, opaque, director: 121 passed, 0 failed; pre-push's expectations step: 1553 tests green; second `lower-std` changed nothing
Gate: green
Deviation: the known defect is a test program that builds a small project of several directories, though I5a says a probe of several files has none, because the issue's *To build* asks for one and a single program can drive it
Found: `NK1152` names the constant instead of the refused function when that function is in another directory: with `extern { fn getpid() -> i32 }` and `pub fn mine() -> i32 { return unsafe { getpid() } }` in `src/other/other.nika`, and `use other` and `comptime TOTAL = other::mine()` in `src/prices/prices.nika`, `nikaia check` says "error[NK1152]: You can't call `TOTAL` while the program is built." and "make `TOTAL` `sync`"; in one file it names `mine`; the old binary does the same; cause suspected in `comptime_forbidden_callee`, not traced; the new test's `.stdout` holds this line and changes with the fix
Needs: none
Changelog: A value computed while the program is built no longer brings in a directory only because it holds an `extern` block, so its build-time program has no empty module for it.
Issue: broke I5, the issue had no probe, only the Found sentence; broke I7, it named no cause, file or function (it is the `Item::Extern` arm of `comptime_piece` in `comptime_tree.nika`)
Owner: none
Comment: none
Friction: a copy of the fixture `directory_packages/reached` brought its git-ignored `target/` along, so old build-time programs showed up beside the new one and the probe had to be made again from a clean project
Pushed: local 8a2bf06bc5c55936e02bdc5902ac332b902c5468
Commit: A build-time run holds an `extern` block only where it reaches it (Fixes #6243)
Files: tests/compiler/tests/known/a_build_time_run_leaves_out_a_directory_of_foreign_functions.nika tests/compiler/tests/known/a_build_time_run_leaves_out_a_directory_of_foreign_functions.stdout crates/nikaia-compiler/src/comptime_tree.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/comptime_tree.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_build_time_run_leaves_out_a_directory_of_foreign_functions.nika tests/compiler/tests/a_build_time_run_leaves_out_a_directory_of_foreign_functions.stdout
Fixes: #6243

> A build-time run no longer writes an empty `pub mod` for a directory it doesn't reach, so #6243 is finished. It is in two local commits, not pushed: the known-defect test, then the fix with `Fixes #6243`.
> 
> **Cause:** the defect was still there on today's `develop`. An `extern` block had no name in the reach, so it counted as always kept. Its directory became part of every run, and because the block itself is left out of the build-time program (ADR-321 D14), only an empty module remained. In the other directory shapes I tried, only those with an `extern` block left an empty module.
> 
> **Fix:** in `comptime_tree.nika`, an `extern` block is now reached by the functions and handles it declares, like any other item. If a run reaches no other directory, its `main.rs` has no `pub mod` lines at all.
> 
> **Checks:**
> - **New test:** `a_build_time_run_leaves_out_a_directory_of_foreign_functions` failed on the old compiler with the extra `pub mod native {`. It passes now, and `nikaia test --known` moved it into `tests/`. It also checks that a value calling a foreign function through another directory is still refused with `NK1152`.
> - **Related tests:** all 121 tests on build-time values, foreign code and directories pass under both settings.
> - **Other checks:** clippy, the unproved-site check and pre-push are green, and a second `lower-std` changed nothing.
> 
> **Also broken, not fixed:** when the refused call is in another directory, `NK1152` names the constant instead of the function. The old compiler does the same.
> 
> ```
> // src/other/other.nika
> extern { fn getpid() -> i32 }
> pub fn mine() -> i32 { return unsafe { getpid() } }
> 
> // src/prices/prices.nika
> use other
> comptime TOTAL = other::mine()
> ```
> 
> This prints ``You can't call `TOTAL` while the program is built`` and advises making `TOTAL` `sync`, which makes no sense for a constant. In the same file it correctly names `mine`. I suspect `comptime_forbidden_callee` doesn't find the callee across directories, but I haven't traced it. The new test's expected output contains this line, so whoever fixes the wording must update it.
