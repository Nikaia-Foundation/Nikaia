Result: done
Tests: `nikaia test --known --filter nikaia_lock_drops` 1 now passes, moved into `tests/` (failed on the old binary); `--both-settings` filters `locked_names_the_lock` 1 ok (fails on the old binary), `nikaia_lock` 3 ok, `warm_build_renews` 1 ok, `director` 24 ok, `crate_` 7 ok, `lock` 150 passed and 1 failed (`nikaia_test_takes_a_blocks_last_run`, which also fails at random on the old binary); `cargo test -p orchestrator --lib cache::` 23 ok; `it` filter `cache` 13 ok; `nikaia test --std --filter directories` 6 ok; full suite not run
Gate: green (fmt, clippy, unproved check, pre-push; badges stale, the driver's)
Deviation: a second defect fixed in its own commit a73d492f95 because the probe's expected output needed it: the `--locked` refusal named a `nikaia.lock` inside a `crate` directory that has none; Rust glue added in `cache.rs`, `manifest.rs` and `project.rs` (`Cache::forget`, `units_gone`, `save_lock`, `renew_lock`, `stale_unit`, `PendingRecord`) because the lock's host is Rust, for #557 / #125, the decision itself is Nikaia
Found: `nikaia_test_takes_a_blocks_last_run` is flaky on the old and the new binary under load, `nikaia test --both-settings --run-all --filter nikaia_test_takes_a_blocks_last_run` shows `+   test result: ok. 1 passed; 0 failed` against `-   test result: ok. 1 passed; 0 failed; 1 taken from their last run`; cause not looked for
Found: `scripts/commit.nika` takes a subject that starts with `--` for an option, also after the `--` separator: `REFUSED: no option --locked names the project's lock for a crate directory (#6241)`
Found: `docs/warnings.baseline` is above the real count for files not touched here: `crates/nikaia-compiler/src/rust.nika NK1261: 0, the census says 1`, `crates/nikaia-compiler/src/sharing.nika NK1385: 0, the census says 1`, `crates/nikaia-compiler/src/surface.nika NK1385: 0, the census says 1`, `crates/nikaia-compiler/src/type_rules.nika NK1261: 0, the census says 1` (end of the output only, there may be more)
Needs: none
Changelog: `nikaia build` now removes entries of files that no longer exist from `nikaia.lock`, and `--locked` refuses a lock that still names one.
Issue: complete
Owner: none
Comment: #5833, its `--locked` refusal named a non-existent `nikaia.lock` for units of a `crate` directory without a manifest; corrected in a73d492f95
Friction: the wide `lock` test filter with its flaky test, and running tests, pre-push and script checks side by side, which pushed two foreground commands over their time limits
Pushed: local ef5831cdf7faf31ce1383432ef2c8919fef243a9
Commit: nikaia.lock drops the units whose files are gone, --locked refuses them
Files: tests/compiler/tests/known/nikaia_lock_drops_a_file_that_is_gone.nika tests/compiler/tests/known/nikaia_lock_drops_a_file_that_is_gone.stdout crates/nikaia/src/project.rs tests/compiler/tests/locked_names_the_lock_a_crate_directory_shares.nika tests/compiler/tests/locked_names_the_lock_a_crate_directory_shares.stdout crates/nikaia-compiler/src/directories.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/directories.rs crates/nikaia/src/manifest.rs crates/orchestrator/src/cache.rs docs/specification/adr/adr-021.md tests/compiler/tests/nikaia_lock_drops_a_file_that_is_gone.nika tests/compiler/tests/nikaia_lock_drops_a_file_that_is_gone.stdout
Fixes: #6241

> #6241 is fixed and committed locally (`ef5831cdf7`, `Fixes #6241`), not pushed.
> 
> **What works now**
> - A build now drops the `nikaia.lock` entries of files that no longer exist, including when it is answered from the cache.
> - `nikaia build --locked` refuses a lock that still names a missing file. It gives that file's name and leaves the lock untouched.
> - Units of a `crate` directory without its own manifest are kept. They sit in the project's lock under paths relative to that directory.
> - ADR-021 has an amendment saying this.
> 
> **How I checked it**
> - I committed the probe alone first as a known defect (`9a16e65e32`). It failed on the old compiler, and `nikaia test --known` has since moved it into `tests/`.
> - The other lock tests, the directory and crate tests, the Rust cache tests and the `directories` tests pass, the compiler tests at both settings.
> - Clippy ends without errors and pre-push shows nothing red apart from the stale badges, which are the driver's.
> - I did not run the full suite.
> 
> **A second defect, fixed in its own commit (`a73d492f95`)**
> - For a `crate` directory, the `--locked` refusal named a file that doesn't exist, such as `src/shapes/nikaia.lock`. It now names the project's lock.
> - Its new test, `locked_names_the_lock_a_crate_directory_shares`, fails on the old compiler.
> 
> **To know when reviewing**
> - **Stricter `--locked`:** a project whose committed lock still has a leftover entry is now refused until someone runs a plain `nikaia build` and commits the lock. I found no such entry in this repository's own locks.
> - **Rust added (for #557 / #125):** the decision about which entries are gone is Nikaia (`directories_units_gone`). The glue in the existing Rust host is `Cache::forget`, `manifest::units_gone`, and changes to `save_lock`, `renew_lock`, `stale_unit` and `PendingRecord` in `project.rs`.
> 
> **Also broken, not touched**
> - **Flaky test:** `nikaia_test_takes_a_blocks_last_run` fails at random, on the old compiler too. Sometimes a remembered run is not reused, so "taken from their last run" is missing from the output. It was the one failure in the `lock` filter (150 passed). The machine was busy at the time, and I did not look for the cause. To reproduce, in `tests/compiler`: `nikaia test --both-settings --run-all --filter nikaia_test_takes_a_blocks_last_run`, a few times.
> - **`scripts/commit.nika`:** it refuses a commit subject that starts with `--` ("no option …"), even after the `--` separator.
> - **Warnings census:** `docs/warnings.baseline` is higher than the real count for a few files I did not touch, for example `rust.nika` NK1261 and `sharing.nika` NK1385.
