Result: done
Tests: `nikaia test --both-settings` on the final build: the three new tests, `use_refused` (5), `project_fresh_roots`, `a_directory_is_a_package` and `a_directory_package_is_tested` all pass; on the build one step earlier (without NK1442) `two_directories_declare_one_name`, `a_private_item_of_a_directory` and the 9 Rust `dependency_ledger` tests also pass; 30 `extend` tests pass for the separate fix; the three new tests and the fix's test fail on the old compiler; the full suite was not run
Gate: green
Deviation: an extra commit `5a83bbd5` fixes `extend` with a call that returns only literals (NK1343), because it blocked item 1; a little Rust glue in `crates/nikaia/src/modules.rs` (fields `module` and `paths` of `Unit`, fn `worded`) and two fields in the existing Rust test `dependency_ledger.rs`, because the code that hands units over is still Rust (for #557 / #125); directories whose name is no identifier (`src/my-dir/`) are now skipped instead of ending in NK1343
Found: a directory package named like a std module breaks another file that uses that module: `src/text/a.nika` with `use text` in `src/main.nika` and `use std::text` plus `text::parse_i64("3")` in `src/other.nika` gives `error[NK1343]: Internal compiler error.` with `Rustc output: unresolved import `text::Decode`.` and `cannot find function `parse_i64` in module `text``
Found: one package imported twice under two names in one file is accepted without a message, perhaps on purpose: `use model as m` and `use model as n`, then `println(f"{m::f() + n::f()}")` prints `14`
Needs: none
Changelog: A directory below another under `src/` is a package too, reached with `use model::rows` and written `rows::Row`, and a dependency with the same name as a directory package is refused (NK1442).
Issue: complete
Owner: none
Comment: none
Friction: the `extend` defect had to be split out and committed with the feature hunks taken out and put back, and the warning count (over 2 minutes a run) went red on NK1350 and NK1308 only after the feature was built, which cost another build
Pushed: local 24da4ddd7f4cd259bb3afaf46070b77fd63c80ad
Commit: A directory and a dependency of one name are refused, NK1442 (#6135)
Files: crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/text_tiers.rs crates/nikaia-compiler/src/text_tiers.nika tests/compiler/tests/a_call_that_hands_back_literals_extends_owned_text.nika tests/compiler/tests/a_call_that_hands_back_literals_extends_owned_text.stdout crates/nikaia-compiler/src/lowered/modules.rs crates/nikaia-compiler/src/lowered/project_members.rs crates/nikaia-compiler/src/modules.nika crates/nikaia-compiler/src/nikaia.proofs crates/nikaia-compiler/src/project_members.nika crates/nikaia/src/modules.rs crates/nikaia/tests/it/dependency_ledger.rs docs/specification/30-nikaia-tooling.md tests/compiler/directory_packages/nested/nikaia.toml tests/compiler/directory_packages/nested/src/main.nika tests/compiler/directory_packages/nested/src/model/row.nika tests/compiler/directory_packages/nested/src/model/rows/row.nika tests/compiler/directory_packages/nested/src/model/rows/test-data/sample.nika tests/compiler/directory_packages/nested/src/net/http/port.nika tests/compiler/tests/a_nested_directory_is_a_package.nika tests/compiler/tests/a_nested_directory_is_a_package.stdout tests/compiler/tests/use_refused_path_nk1337.stdout tests/compiler/directory_packages/ends/nikaia.toml tests/compiler/directory_packages/ends/src/a/rows/name.nika tests/compiler/directory_packages/ends/src/b/rows/name.nika tests/compiler/directory_packages/ends/src/main.nika tests/compiler/tests/two_directories_end_in_one_name.nika tests/compiler/tests/two_directories_end_in_one_name.stdout tests/compiler/directory_packages/clash/dep/nikaia.toml tests/compiler/directory_packages/clash/dep/src/lib.nika tests/compiler/directory_packages/clash/nikaia.toml tests/compiler/directory_packages/clash/src/main.nika tests/compiler/directory_packages/clash/src/model/side.nika tests/compiler/tests/a_directory_and_a_dependency_of_one_name.nika tests/compiler/tests/a_directory_and_a_dependency_of_one_name.stdout
Fixes: #6135

> "A nested directory is a package too (`use model::rows`), and a dependency of the same name as a directory is refused" (#6135) is finished. It is in four local commits, nothing pushed, and the last one carries `Fixes #6135`.
> 
> **What works now**
> - **Nested packages (`48a19971`):** `use model::rows` finds `src/model/rows/` and its names are written `rows::Row`.
>   - `model` and `model::rows` can both declare `Row`.
>   - A directory that holds only directories is just a step in the path.
>   - A path that names no directory is still refused with NK1337, now with one more note line.
> - **Two packages with one last segment (`0ab3f542`):** `use a::rows` and `use b::rows` in one file is refused as NK1338, and `as` settles it.
> - **Name clash (`24da4ddd`):** a `[dependencies]` key and a directory package of one name are refused as NK1442. The message names both, and its row is in the table of `30-nikaia-tooling.md`. Before, the directory won silently.
> 
> **How I checked it**
> - The three new tests pass under both settings and fail on the compiler from before this work.
> - The neighbouring `use` and directory-package tests, the Rust `dependency_ledger` tests, clippy and the pre-push checks are green.
> - A hand probe with looping symbolic links under `src/` ends and prints the right result. No test covers that.
> 
> **Beyond the issue**
> - **Separate compiler fix (`5a83bbd5`):** extending a list of owned texts with a call that returns only literals ended in the internal error NK1343. It blocked item 1, so I fixed it first, with its own test.
> - **Rust touched, for #557 / #125:** `crates/nikaia/src/modules.rs` passes two new fields through and calls the Nikaia code. The existing `dependency_ledger.rs` test names those fields.
> 
> **Behaviour to know about**
> - A directory whose name is no identifier, such as `src/my-dir/`, is now skipped; it used to end in NK1343.
> - Where two packages share a last segment, a message may show the internal name, such as `a_rows::Row`.
> - `check --tree` shows the rewritten import, not the line as written.
> - A directory that is only a step in a path is not refused when a dependency has its name.
> 
> **Also broken, not fixed**
> 
> Found: a directory package named like a `std` module breaks another file that uses that module, with NK1343 (`unresolved import text::Decode`, `cannot find function parse_i64 in module text`). It was there before this work.
> ```nika
> // src/text/a.nika
> pub fn f() -> i64 { return 7 }
> // src/main.nika
> use text
> fn main() throws { println(f"{text::f()} {other()}") }
> // src/other.nika
> use std::text
> pub fn other() -> i64 { return text::parse_i64("3") ?? 0 }
> ```
> 
> Found: one package imported twice under two names in one file is accepted without a word. This may be intended, as I know of no rule against it.
> ```nika
> use model as m
> use model as n
> fn main() throws { println(f"{m::f() + n::f()}") }   // prints 14
> ```
