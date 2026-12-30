Result: done
Tests: `nikaia test --known` failed the new test `a_renamed_error_two_packages_down_is_seen` before the fix and moved it into `tests/` after it; `nikaia test --both-settings` on the filters a_renamed_error_two, ledger, a_cached, of_a_dependency, dependencys, two_packages: 44 passed, 0 failed; `cargo test --test it` on dependency_ledger::, cache::, contracts_across::, project::: 81 passed, 0 failed; the three-package probe shows the new error name after a plain build; full suite not run
Gate: green
Deviation: none
Found: a program's ledger lists the one `impl Error for Seventh` of a package two down 16 times, under every mix of prefixes, e.g. `[impl."lib::base::Error for lib::Seventh"]` and `[impl."base::Error for Seventh"]` in `app/nikaia.contracts` (app -> lib -> base, base with `pub enum Seventh { Odd }` and `impl Error for Seventh`); cause not looked into
Found: `NIKAIA_NO_CACHE=1 nikaia build --project app` still gave the old cached ledger, where `nikaia build --project app --no-cache` gave the right one; whether the variable is meant to work for a project build was not checked
Needs: none
Changelog: Renaming an error in a package two levels down now updates the program's `nikaia.contracts` on the next build, without a change in the program or its direct dependency.
Issue: complete
Owner: none
Comment: none
Friction: the first expected output of the new test had the error names in the wrong order (the ledger sorts them), which cost one more test run
Pushed: local 355df0df943818aa3420917d9d69740635ea1c67
Commit: A program's cache key names the ledgers its packages ship (Fixes #6240)
Files: tests/compiler/tests/known/a_renamed_error_two_packages_down_is_seen.nika tests/compiler/tests/known/a_renamed_error_two_packages_down_is_seen.stdout crates/nikaia/src/contracts.nika crates/nikaia/src/lowered.rs crates/nikaia/src/lowered/contracts.rs crates/nikaia/src/project.rs tests/compiler/tests/a_renamed_error_two_packages_down_is_seen.nika tests/compiler/tests/a_renamed_error_two_packages_down_is_seen.stdout
Fixes: #6240

> #6240 is fixed: with app -> lib -> base, renaming an error of base now updates the app's `nikaia.contracts` on the next plain build.
> 
> **Cause:** the app's ledger is inferred from the ledger `lib` ships, and that one changes when `base` changes. The app's cache key held only the files of the app and of `lib`, so an edit in `base` hit the old cache entry. A build with `--no-cache` was always right.
> 
> **The change:** the key now also holds the digest of each dependency's `nikaia.contracts` and of the `nikaia.derived` beside it.
> - The new function is `shipped_key`, written in Nikaia in `crates/nikaia/src/contracts.nika`.
> - The only Rust added is the call to it in `read_program` in `crates/nikaia/src/project.rs`, where the key is put together.
> - The digests go into the build's choices, not the source hash the lockfile records.
> 
> **How I checked it:**
> - **Probe:** the three-package project kept the old name in the app's ledger with the compiler from before the change. With the new one it shows the new name after a plain `build`.
> - **New test:** `a_renamed_error_two_packages_down_is_seen` failed before the fix, and `nikaia test --known` then moved it into `tests/`.
> - **Related tests:** 44 related programs in `tests/compiler` pass at both settings, including `a_fresh_project_infers_its_ledger_once` and `a_cached_crate_infers_no_ledger`. The 81 Rust tests I selected (dependency ledger, cache, contracts, project) pass too. Clippy and the pre-push checks are clean. I did not run the full suite.
> 
> There are two local commits, not pushed: `9ff8842c` (the known-defect test alone) and `355df0df` (`Fixes #6240`). Nothing is left to do on the issue.
> 
> **Also seen, not looked into:**
> - **Extra impl entries:** the app's ledger lists the one `impl Error for Seventh` of `base` 16 times, under every mix of prefixes. Examples are `[impl."lib::base::Error for lib::Seventh"]` and `[impl."base::Error for Seventh"]`. Most of these name things that don't exist. To see it, build the three packages with `pub enum Seventh { Odd }` and `impl Error for Seventh` in `base`, then read `app/nikaia.contracts`.
> - **`NIKAIA_NO_CACHE=1`:** it had no effect on `nikaia build --project app`; only `--no-cache` did. I don't know if that is meant.
