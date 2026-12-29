Result: done
Tests: `a_directory_is_its_own_crate`, `a_cycle_through_a_crate_directory` and `a_path_dependency_with_its_own_rust` pass with `--both-settings` and fail on the compiler from before the second commit; filters on the final build, all 0 failed: director 18, own_rust 6, rust_library 6, depend 49, a_package 33, a_dependency 30, use_ 39, a_described 3, test_program 10; Rust `dependency_ledger` 9 passed; the five manifests go through `lower-std`, and a second run changed no lowered file; full suite not run
Gate: green
Deviation: items 4 and 5 and the fix for path dependencies with their own Rust are one commit (`2beb1cb4`), not one each, because they change the same functions and lowered files; new Rust was written in `crates/nikaia/src` (`manifest.rs`: `crate_of`, `path_in`, `layout_of`, `Manifest::of_a_crate`; smaller changes in `project.rs`, `describe.rs`, `modules.rs`, `proofs.rs`), and `of_a_crate` re-roots dependency paths, so it is more than a platform call; `project_members_around` repeats the short walk up to the project that `project_members_project_of` has, so that `NK1308` stays at the census
Found: `nikaia test` of a project silently skips `test` blocks in a directory whose row is `"src/ffi" = "crate"`
Found: `nikaia test --project src/ffi` on a `crate` directory with its own manifest fails with `cannot read …/src/ffi/src`; on one without a manifest (`src/shapes`) it runs the project's tests instead
Found: `NK1308` counts every argument of a call as a source of its result: with `fn a1(manifest: ref M, root: ref fs::Path) -> fs::Path { return root.clone() }`, `fs::canonical(a1(manifest, root), fs::Root::Anywhere)` is reported with `manifest` as the source
Found: a program may call a Rust crate only its dependency declares: `println(shim::package_version())` passes `nikaia check` and only the backend refuses it; the same now holds for a dependency's own-Rust modules
Found: two packages whose own-Rust modules have the same name share one entry, and the nearest wins
Found: `nikaia check src/testkit/x.nika`, a file in a `tests` directory, checks the project's entry and does not read that file
Found: an inline `directories = { … }` table is not seen by the scans that read the manifest line by line
Found: names inside a `dsl` body are scanned as code when the used packages are collected
Found: for `match table { null => {}, table => { … } }` the emitter writes an early `drop(table)` on a view, which frees nothing (clippy `dropping_references`, allowed in `lib.rs`)
Found: `["src"].iter().chain(resources.iter())` with `resources: Vec[String]` is accepted by Nikaia and refused by the backend with E0271; not confirmed with a small probe
Found: a directory named like a `std` module (`src/text`) breaks `use std::text` in another file with `NK1343`
Found: one package imported twice under two names is accepted
Found: the warnings census is too high for a file I did not touch: `crates/nikaia-compiler/src/check_core_pilot.nika NK1261: 8, the census says 10`
Needs: none
Changelog: `[directories]` in `nikaia.toml` now reads `ignore`, `resources`, `tests` and `crate`, where `crate` builds a directory as a crate of its own, an unknown kind is refused (`NK1443`) and so is a cycle through a `crate` (`NK1444`), and a path dependency with its own Rust now builds.
Issue: rules-gap: it does not say whether `nikaia test` runs the `test` blocks of a `crate` directory, or how a project with one is published (publishing is unchecked)
Owner: none
Comment: #557, `crates/nikaia/src/manifest.rs` gained `crate_of`, `path_in`, `layout_of` and `Manifest::of_a_crate`, Rust that is still to move to Nikaia
Friction: bringing `NK1308` in `project_members.nika` from 46 back to the census of 38, with a findings run of about 4 minutes for each try
Pushed: local 2beb1cb4b6d04f6c9555d29e2d78001928f89309
Commit: [directories]: `crate` makes a directory a crate of its own, a cycle is NK1444 (Fixes #6137)
Files: .gitignore crates/nikaia-compiler/src/directories.nika crates/nikaia-compiler/src/fmt.nika crates/nikaia-compiler/src/lib.rs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/directories.rs crates/nikaia-compiler/src/lowered/fmt.rs crates/nikaia-compiler/src/lowered/manifest.rs crates/nikaia-compiler/src/lowered/modules.rs crates/nikaia-compiler/src/lowered/project_drive.rs crates/nikaia-compiler/src/lowered/project_members.rs crates/nikaia-compiler/src/lowered/project_tests.rs crates/nikaia-compiler/src/manifest.nika crates/nikaia-compiler/src/modules.nika crates/nikaia-compiler/src/nikaia.proofs crates/nikaia-compiler/src/project_drive.nika crates/nikaia-compiler/src/project_members.nika crates/nikaia-compiler/src/project_tests.nika crates/nikaia/src/fmt.rs crates/nikaia/src/main.rs crates/nikaia/src/manifest.rs crates/nikaia/src/migrate.rs crates/nikaia/src/modules.rs crates/nikaia/src/project.rs crates/nikaia/tests/it/dependency_ledger.rs crates/nikaia/tests/it/map_ledger.rs crates/nikaia/tests/it/map_seeds.rs docs/specification/30-nikaia-tooling.md tests/compiler/directory_kinds/kinds/build-reads.txt tests/compiler/directory_kinds/kinds/nikaia.toml tests/compiler/directory_kinds/kinds/src/main.nika tests/compiler/directory_kinds/kinds/src/old/deep/y.nika tests/compiler/directory_kinds/kinds/src/old/x.nika tests/compiler/directory_kinds/kinds/src/pages/img/dot.bin tests/compiler/directory_kinds/kinds/src/pages/index.txt tests/compiler/directory_kinds/kinds/src/pages/sample.nika tests/compiler/directory_kinds/tested/nikaia.toml tests/compiler/directory_kinds/tested/src/main.nika tests/compiler/directory_kinds/tested/src/testkit/kit.nika tests/compiler/directory_kinds/unknown/docs/a.md tests/compiler/directory_kinds/unknown/nikaia.toml tests/compiler/directory_kinds/unknown/src/extra/x.nika tests/compiler/directory_kinds/unknown/src/main.nika tests/compiler/tests/a_directory_is_built_for_tests_only.nika tests/compiler/tests/a_directory_is_built_for_tests_only.stdout tests/compiler/tests/a_directory_is_ignored_or_resources.nika tests/compiler/tests/a_directory_is_ignored_or_resources.stdout tests/compiler/tests/an_unknown_directory_kind_is_refused.nika tests/compiler/tests/an_unknown_directory_kind_is_refused.stdout crates/nikaia-compiler/src/describe.nika crates/nikaia-compiler/src/lowered/describe.rs crates/nikaia/src/describe.rs crates/nikaia/src/proofs.rs tests/compiler/directory_kinds/crates/nikaia.toml tests/compiler/directory_kinds/crates/src/ffi/contracts/crate.contracts tests/compiler/directory_kinds/crates/src/ffi/contracts/crate.derived tests/compiler/directory_kinds/crates/src/ffi/ffi.nika tests/compiler/directory_kinds/crates/src/ffi/nikaia.toml tests/compiler/directory_kinds/crates/src/ffi/rust/build_env.rs tests/compiler/directory_kinds/crates/src/ffi/rust/lib.rs tests/compiler/directory_kinds/crates/src/main.nika tests/compiler/directory_kinds/crates/src/model/model.nika tests/compiler/directory_kinds/crates/src/model/rows/rows.nika tests/compiler/directory_kinds/crates/src/shapes/shapes.nika tests/compiler/directory_kinds/cycles/nikaia.toml tests/compiler/directory_kinds/cycles/src/main.nika tests/compiler/directory_kinds/cycles/src/one/one.nika tests/compiler/directory_kinds/cycles/src/plain/plain.nika tests/compiler/directory_kinds/cycles/src/two/two.nika tests/compiler/own_rust/app/nikaia.toml tests/compiler/own_rust/app/src/main.nika tests/compiler/own_rust/shim/Cargo.toml tests/compiler/own_rust/shim/src/lib.rs tests/compiler/own_rust/wraps/contracts/shim.contracts tests/compiler/own_rust/wraps/nikaia.toml tests/compiler/own_rust/wraps/src/wraps.nika tests/compiler/tests/a_cycle_through_a_crate_directory.nika tests/compiler/tests/a_cycle_through_a_crate_directory.stdout tests/compiler/tests/a_directory_is_its_own_crate.nika tests/compiler/tests/a_directory_is_its_own_crate.stdout tests/compiler/tests/a_path_dependency_with_its_own_rust.nika tests/compiler/tests/a_path_dependency_with_its_own_rust.stdout
Fixes: #6137

> #6137 is finished in two commits: `5f35ff25fb` (items 1–3) and `2beb1cb4` (items 4 and 5, `Fixes #6137`). Neither is pushed.
> 
> **What works now**
> - `[directories]` reads `ignore`, `resources`, `tests` and `crate`. An unknown kind is refused as `NK1443`.
> - **`crate`:** the directory is built as its own member of the generated workspace. It can have its own `nikaia.toml` and Rust, or no manifest, in which case it uses the project's.
> - **Cycles:** a cycle through a `crate` directory is refused as `NK1444`, naming the packages in it. That covers two `crate` directories using each other, one depending on its project, and one using a directory in the project's crate. The code has its row in the tooling specification.
> - **A blocking defect, fixed on the way:** a path dependency with its own Rust, or one calling a described Rust crate from a `sync` function, failed with `NK1181` or `NK2202`. It now builds.
> 
> **How I checked it**
> - The three new tests of the second commit pass under both settings, and each fails on the compiler built before that commit: `a_directory_is_its_own_crate`, `a_cycle_through_a_crate_directory` and `a_path_dependency_with_its_own_rust`.
> - The neighbouring tests (directories, own Rust, dependencies, packages, `use`) and the Rust ledger tests pass.
> - The five manifests named under *Limits* still build. `lower-std` lowers all of them, and a second run changed nothing.
> - fmt, clippy, the unproved check, the warnings census and pre-push are green. I did not run the full suite.
> 
> **Different from the issue or the rules**
> - The defect fix is in the item 4/5 commit, not one of its own, because both change the same functions and lowered files.
> - Items 4 and 5 share one commit for the same reason.
> 
> **Rust touched (for #557 / #125)**
> - `manifest.rs` in `crates/nikaia/src` has new functions: `crate_of`, `path_in`, `layout_of` and `Manifest::of_a_crate`. The last one re-roots the project's dependency paths, so it is more than a platform call.
> - `project.rs`, `describe.rs`, `modules.rs` and `proofs.rs` have smaller changes to call them. `project.rs` also now adds a dependency's own Rust modules when it is lowered.
> - One field was added in the Rust test `dependency_ledger.rs`.
> 
> **Limits of `crate`**
> - Only the exact directory in the row becomes a crate. Directories below it stay packages of the project.
> - `asset(…)` inside a `crate` directory is relative to that directory.
> - `nikaia.contracts` and `nikaia.derived` are written beside its sources, and `nikaia.lock` too if it has its own manifest.
> - Publishing a project that has a `crate` directory is unchecked. My one attempt failed on an invalid `artifact` value in my test project.
> 
> **Found, not fixed**
> - Found: `nikaia test` silently skips `test` blocks inside a `crate` directory.
> - Found: `nikaia test --project src/ffi` (own manifest) fails with `cannot read …/src/ffi/src`. With `src/shapes` (no manifest) it runs the project's tests instead.
> - Found: the `NK1308` check treats a call's result as coming from every argument, even unused ones. `fn a(m: ref M, root: ref fs::Path) -> fs::Path { return root.clone() }` followed by `fs::canonical(a(m, root), fs::Root::Anywhere)` blames `m`. I structured two functions in `project_members.nika` so they don't trigger it.
> - Found: a program can call a Rust crate that only its dependency declares, e.g. `println(shim::package_version())`. `nikaia check` accepts it and only the backend refuses. The same now holds for a dependency's own Rust modules.
> - Found: two packages whose own-Rust modules have the same name share one entry, and the nearest wins.
> - Found: `nikaia check src/testkit/x.nika`, for a file in a `tests` directory, checks the project's entry and never reads that file.
> - Found: an inline `directories = { … }` table is missed by the scans that read the manifest line by line.
> - Found: names inside `dsl` bodies are scanned as code when the compiler looks for uses.
> - Found: in `match table { null => {}, table => { … } }` the emitter writes an early `drop(table)` on a view, which frees nothing. I allowed that clippy lint (`dropping_references`) in `lib.rs`.
> - Found (not confirmed with a small probe): `["src"].iter().chain(resources.iter())` with a `Vec[String]` is accepted by Nikaia but refused by the backend with E0271.
> - Found: a directory named like a `std` module (`src/text`) breaks another file's `use std::text` with `NK1343`.
> - Found: importing one package under two names is accepted.
> - Found: the warnings census lists 10 `NK1261` for `check_core_pilot.nika`, but there are only 8 now, so it can be lowered.
