Result: done
Tests: new `use_official_package_in_a_single_file` and `lsp_single_file_takes_in_an_official_package` fail on `$NIKAIA_OLD` and pass now; `nikaia test --both-settings` with filters `use_`, `lsp_`, `corpus_shares`, `a_test_program_reaches`, `ran_`: 49 passed, 1 failed (`ran_vars_hold_every_read`, which fails on `$NIKAIA_OLD` too); `cargo test --test it` for `project::`, `specification::`, `modules::`, `run_fast::`, `accepted_sweep::`: 99 passed, 1 ignored; a copy of `benches/page.nika` ran outside a project
Gate: green
Deviation: `nikaia build` and `nikaia test` take no single file, so nothing was built for them, while `lower`, `check --rustc` and the language server were covered too; `NK1339` names no nearest official name, because the project check (`NK1341`) does not either; the test reads JSON with `json::parse`, because `json::read[T]` is not built; adapters in the Rust files `crates/nikaia/src/project.rs` and `crates/nikaia/src/modules.rs` were changed to hand the packages through
Found: `ran_vars_hold_every_read` fails with `Error: no such file or directory: packages/parser-generator/oracle/crate`, an untracked symlink to `/tmp/claude-ODa8/wg`, which is gone
Found: `json::read[Contact]("{\"name\": \"Ada\", \"age\": 36}")` is refused in a project too, with error[NK1230]: `Contact` is a type, not a value; Part III 17.3 specifies `json::read[T]` and `json::write[T]`, but `packages/json` has neither
Found: Part III 17.3 lists `csv` as an official package, but `project_members_official()` does not list it and there is no `packages/csv` (seen in the source, `use csv` was not run)
Found: the head comment of `examples/fortunes/nikaia.toml` still says "a single file has no dependencies (NK1339)", which now holds only for packages that are not official, as `http` is
Needs: none
Changelog: A single file outside a project takes in an official package: `use json` or `use html` needs no `nikaia.toml`.
Issue: wrong, rule number not looked up in docs/issues.md: *To build* 2 asks for `nikaia build` and `nikaia test` of a single file, and neither command takes one
Owner: none
Comment: #539, `json::read[T]`, `json::write[T]` and the package `csv` are in Part III 17.3 but not built, and `json::read[T]` is refused with a misleading `NK1230`
Friction: a second `lower-std` and build cycle, because I ran `scripts/warnings.nika` on the changed compiler files only after the first build and it showed 11 new NK1308 warnings; a test run with filters that were too broad (203 tests) was also stopped
Pushed: local 7aed6e08f209828a122c24f1fc783af54cf58532
Commit: A single file outside a project takes in an official package by its `use` (Fixes #6115)
Files: benches/game/json/tree/nikaia.toml crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/modules.rs crates/nikaia-compiler/src/lowered/project_members.rs crates/nikaia-compiler/src/modules.nika crates/nikaia-compiler/src/project_members.nika crates/nikaia/src/modules.rs crates/nikaia/src/project.rs docs/specification/30-nikaia-tooling.md docs/specification/adr/adr-338.md docs/warnings.baseline tests/compiler/tests/a_test_program_reaches_its_package_rust_crates.nika tests/compiler/tests/corpus_shares_one_undecided_value_and_needs_no_tether.nika tests/compiler/tests/corpus_shares_one_undecided_value_and_needs_no_tether.stdout tests/compiler/tests/lsp_single_file_takes_in_an_official_package.nika tests/compiler/tests/lsp_single_file_takes_in_an_official_package.stdout tests/compiler/tests/use_official_package_in_a_single_file.nika tests/compiler/tests/use_official_package_in_a_single_file.stdout tests/compiler/tests/use_refused_alone_nk1339.nika

> "A single file outside a project takes in an official package by its `use`" (#6115) is done and committed locally with `Fixes #6115`. It is not pushed.
> 
> **What works now**
> - Outside a project, `nikaia run page.nika` prints a page made by a `dsl html` template with `use html`. I ran a copy of `benches/page.nika` from a scratch folder.
> - `use json`, and `use json as j`, work the same way.
> - It works with `nikaia run`, `check`, `check --rustc`, `lower` and in the language server, including for unsaved text. No `nikaia.lock` is written beside the file.
> - `use other` is still `NK1339`, with its help unchanged.
> - ADR-338 D3 and Part III (single files, 17.3 and the `NK1339` row) say so.
> - The two bench files are gone from the corpus test's refused list.
> 
> **How I checked it**
> - There are two new tests: `use_official_package_in_a_single_file` and `lsp_single_file_takes_in_an_official_package`. Both fail on the old compiler and pass now.
> - 49 of the 50 related compiler tests pass at both settings; the one failure is described below.
> - The related Rust tests (99), clippy and pre-push are green.
> 
> **Different from the issue**
> - `nikaia build` and `nikaia test` take no single file, so nothing changed there.
> - `NK1339` does not suggest the nearest official name, because the check inside a project doesn't either.
> - The Rust changes are only in the existing adapters, which pass the packages through. "One test program" and "one lone file" are now read by one shared function, which also lowered the warnings census by one.
> - I corrected a comment in `benches/game/json/tree/nikaia.toml` that said a single file can't use `json`.
> 
> **Also seen broken (not touched)**
> - **Failing test:** `ran_vars_hold_every_read` also fails on the old compiler. `packages/parser-generator/oracle/crate` is an untracked link to a deleted folder, `/tmp/claude-ODa8/wg`. Whoever made the link should remove it.
> - **`json::read[T]` is specified but not in the package:** `json::read[Contact]("{\"name\": \"Ada\"}")` gives a misleading `NK1230: Contact is a type, not a value`, in a project too. `json::write[T]` isn't there either.
> - **`csv` is not available:** the specification calls it an official package, but it is neither on the compiler's list nor in `packages/`, so `use csv` is still refused.
> - **Outdated comment:** `examples/fortunes/nikaia.toml` still says a single file has no dependencies. Its point holds, since `http` is not an official package.
