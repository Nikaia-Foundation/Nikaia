Result: done
Tests: the four new tests (`a_directory_is_a_package`, `two_directories_declare_one_name`, `a_private_item_of_a_directory_is_refused`, `a_directory_package_is_tested`) pass with `--both-settings` on the new compiler and fail on the old one (786076a5dec5); the existing tests matching `package` (86), `dependenc` (45) and `test_block` (3) pass at one setting; `cargo test -p nikaia --test it dependency_ledger` 9 passed; the language server checked by hand only (no false error, definition across directories, a type error reported); the full suite was not run
Gate: green
Deviation: the code of all four steps is in one commit (72e121ada4) and 909005fb1e holds only the test and fixture of step 4, because splitting it would leave lowered files that do not match their source; the Rust in `crates/nikaia/src/modules.rs` and `project.rs` does more than hand values through (it picks the ledger and emitter tables per package and parses and refines the tests per package), because the code that had to change is existing Rust, so it belongs on the list for #557 / #125
Found: a type of a package beneath a dependency is unknown to the program that uses the dependency, on the old compiler with plain path dependencies too: with `pub fn row() -> inner::Row { return inner::Row { v: 5 } }` in `lib`, `println(f"{lib::row().v}")` in `app` gives `error[NK1245]: The compiler can't tell what type `lib::row().v` is.`
Found: running tests or programs that use the official packages rewrites the checked-in `packages/{db,json,nkpkg,toml}/nikaia.lock`: `-toolchain = "rustc 1.100.1 (20ddd0171 2026-11-25)"` `+toolchain = "rustc 1.101.0 (4fe83d837 2026-12-22)"`
Needs: none
Changelog: A directory under `src/` that holds `.nika` files is now a package of the project: `use model` reaches the public items of `src/model/`, and `nikaia check`, `run`, `test`, `fmt` and the editor read its files.
Issue: wrong I<n> not determined, as I did not read docs/issues.md in this run; the fact: its limit that Rust in `project.rs` and `modules.rs` only hands values through could not be kept, since the per-package emitter tables and test parsing are Rust there; it also does not say whether a program under `tests/` may `use` a directory package (today `NK1341`)
Owner: none
Comment: #538, directory packages work as `mod`s of the project's crate; nested directories, a clash with a dependency, cycles, `[directories]` and `use model` from a program under `tests/` are still open
Friction: extra rounds of `lower-std` and build, because I ran `scripts/warnings.nika` to the end only after the build, and its five new NK1308 warnings and the empty parent path of a bare file name each changed the source again
Pushed: local 909005fb1e1ae279eb86440ab68c26f3a18e4f81
Commit: The tests, the formatter and the messages of a directory package are tested
Files: crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/modules.rs crates/nikaia-compiler/src/lowered/project_members.rs crates/nikaia-compiler/src/modules.nika crates/nikaia-compiler/src/nikaia.proofs crates/nikaia-compiler/src/project_members.nika crates/nikaia/src/modules.rs crates/nikaia/src/project.rs crates/nikaia/src/sysroot.rs crates/nikaia/tests/it/dependency_ledger.rs tests/compiler/directory_packages/one/nikaia.toml tests/compiler/directory_packages/one/src/main.nika tests/compiler/directory_packages/one/src/model/row.nika tests/compiler/directory_packages/private/nikaia.toml tests/compiler/directory_packages/private/src/main.nika tests/compiler/directory_packages/private/src/model/row.nika tests/compiler/directory_packages/two/nikaia.toml tests/compiler/directory_packages/two/src/main.nika tests/compiler/directory_packages/two/src/model/ending.nika tests/compiler/directory_packages/two/src/model/row.nika tests/compiler/directory_packages/two/src/view/row.nika tests/compiler/tests/a_directory_is_a_package.nika tests/compiler/tests/a_directory_is_a_package.stdout tests/compiler/tests/a_private_item_of_a_directory_is_refused.nika tests/compiler/tests/a_private_item_of_a_directory_is_refused.stdout tests/compiler/tests/two_directories_declare_one_name.nika tests/compiler/tests/two_directories_declare_one_name.stdout tests/compiler/directory_packages/tested/nikaia.toml tests/compiler/directory_packages/tested/src/main.nika tests/compiler/directory_packages/tested/src/model/twice.nika tests/compiler/tests/a_directory_package_is_tested.nika tests/compiler/tests/a_directory_package_is_tested.stdout
Fixes: #6134

> A directory under `src/` is now a package of the project, and all four steps of "A directory under `src/` is a package of the project and a `mod` of its one crate" (#6134) are built. They are in two local commits, not pushed: `72e121ada4`, and `909005fb1e` with `Fixes #6134`.
> 
> **What works**
> - **Found and checked:** `use model` finds `src/model/`, and its files are checked against their own ledger entries. The probe prints `1`.
> - **One crate:** the package is emitted as `pub mod model`. The generated workspace has one member for the project, plus one for each real dependency.
> - **Own namespace:** two directories that both declare `pub struct Row` build and run together. Naming a private item of `model` from another package gives `NK1110`.
> - **Other commands:** `nikaia test` runs the tests written in a directory package, and a failing one names its file and line. `nikaia fmt --check` finds its files, and `nikaia check src/model/row.nika` reads the file as part of the project, also when run from inside that directory.
> - **Dependencies:** a path dependency that has directories of its own also builds and runs.
> 
> **How I checked it**
> - The four new tests pass under both settings and fail on the old compiler.
> - The existing tests whose names match `package`, `dependenc` and `test_block` pass (134 test runs), as do the nine Rust tests matching `dependency_ledger`.
> - Clippy, the pre-push checks and the warnings census are green.
> - I checked the editor by hand only: the language server showed no false errors, jumped from one directory to another, and reported a type error I introduced. No test covers this.
> 
> **Built otherwise than the issue says**
> - The first commit holds the code for all four steps, because splitting it would have left lowered files that don't match their source. The second holds only the step 4 test and its fixture.
> - The Rust side does more than hand values through. `crates/nikaia/src/modules.rs` and `project.rs` now choose the ledger and emitter tables per package, and parse and refine the tests per package. This is existing Rust extended, and belongs on the list for #557 / #125.
> - A function in a directory package that is called from outside it counts as able to pause unless it says `sync`, as with a dependency.
> - `nikaia.proofs` lost 27 lines when `lower-std` rewrote it, and gained none.
> 
> **Left**
> - Nested directories, name clashes with a dependency, cycles and `[directories]` are the next steps the issue names. I tested none of them.
> - `use model` in a program under the project's `tests/` still gives `NK1341`; the issue doesn't ask for it.
> 
> **Found:** a type from a package beneath a dependency is unknown to the program that uses the dependency. The old compiler does the same with ordinary path dependencies:
> ```nika
> // inner:  pub struct Row { pub v: i64 }
> // lib:    pub fn row() -> inner::Row { return inner::Row { v: 5 } }
> // app:    println(f"{lib::row().v}")   // NK1245: can't tell what type `lib::row().v` is
> ```
> 
> **Found:** running tests or programs that use the official packages rewrites the `toolchain` line in `packages/{db,json,nkpkg,toml}/nikaia.lock`, because the installed `rustc` is 1.101.0 and the files say 1.100.1. I put the lines back.
> 
> My formatter run also briefly rewrote three test files that aren't mine. I restored them to their committed content.
