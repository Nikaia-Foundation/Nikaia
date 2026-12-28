Result: done
Tests: `nikaia test --std` 397 passed, 0 failed, the 27 new blocks among them; with `--both-settings` the three new programs, `lower_std_cache_count_leaves_dependencies_out`, and the filters `a_manifest` (3), `a_feature_set_rustc` (1), `raw_sinks_manifest` (1) and `project_target_dir` (2, on the build before the last test-helper edit) all passed; the other Rust tests in `tests/it` were only compiled, not run
Gate: green
Deviation: the choice of runtime crates and of the `trace` feature moved into `project_settings.nika`, so `runtime_features` is gone instead of private; `mod baton` is deleted, its panic text now in `emit_host.nika`, and its test `a_full_slot_gives_its_value` has no successor because its function is gone; the `changed_lines` wrapper and the always-empty flag of `Manifest::setting` were removed as unused; both steps are one commit because neither compiles without the other
Found: `crates/nikaia/src/cexport.rs` has `pub fn node_gyp` (line 64) and `pub fn nothing_exported` (line 73), and a search of `crates` finds no user of either
Found: `scripts/commit.nika` printed "NOTE: could not update the shared index (another git holds .git/index.lock?)" after commit 7fd09e09ee, yet `git status --short` right after was empty; cause not looked for
Found: `scripts/unproved.nika -- --check` prints "crates/nikaia-compiler/src: index 827, overflow 885, division 3, pub-field 0: fell, --refresh writes it lower"; whether this work or an earlier commit lowered it was not checked, and the ledger was not refreshed
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: `lower-std` refusals in the new test blocks took several full rounds of some minutes each, and `pre-push.nika` was killed once by the 10-minute limit and had to be run again
Pushed: local 7fd09e09eec146e73ec4f931ba9ec0357e38d4b0
Commit: The Rust unit tests of `nikaia` are Nikaia tests
Files: .github/workflows/suite.yml crates/nikaia-compiler/src/boundaries.nika crates/nikaia-compiler/src/cexport_model.nika crates/nikaia-compiler/src/diffs.nika crates/nikaia-compiler/src/emit_build.nika crates/nikaia-compiler/src/emit_host.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/boundaries.rs crates/nikaia-compiler/src/lowered/cexport_model.rs crates/nikaia-compiler/src/lowered/diffs.rs crates/nikaia-compiler/src/lowered/emit_build.rs crates/nikaia-compiler/src/lowered/emit_host.rs crates/nikaia-compiler/src/lowered/manifest.rs crates/nikaia-compiler/src/lowered/project_settings.rs crates/nikaia-compiler/src/lowered/project_tests.rs crates/nikaia-compiler/src/lowered/proofs_answers.rs crates/nikaia-compiler/src/lowered/specbook.rs crates/nikaia-compiler/src/lowered/sysroot_cache.rs crates/nikaia-compiler/src/lowered/sysroot_package.rs crates/nikaia-compiler/src/manifest.nika crates/nikaia-compiler/src/nikaia.proofs crates/nikaia-compiler/src/project_settings.nika crates/nikaia-compiler/src/project_tests.nika crates/nikaia-compiler/src/proofs_answers.nika crates/nikaia-compiler/src/specbook.nika crates/nikaia-compiler/src/sysroot_cache.nika crates/nikaia-compiler/src/sysroot_package.nika crates/nikaia/Cargo.toml crates/nikaia/src/baton.rs crates/nikaia/src/emit/host.rs crates/nikaia/src/lib.rs crates/nikaia/src/manifest.rs crates/nikaia/src/project.rs crates/nikaia/src/sysroot.rs crates/nikaia/tests/it/main.rs crates/nikaia/tests/it/units/baton.rs crates/nikaia/tests/it/units/cexport.rs crates/nikaia/tests/it/units/diagnostics.rs crates/nikaia/tests/it/units/emit.rs crates/nikaia/tests/it/units/manifest.rs crates/nikaia/tests/it/units/mod.rs crates/nikaia/tests/it/units/project.rs crates/nikaia/tests/it/units/proofs.rs crates/nikaia/tests/it/units/specbook.rs crates/nikaia/tests/it/units/sysroot.rs docs/builder-facts-lookup.md docs/selfhosting-plan.md scripts/drive.nika tests/compiler/tests/a_compiled_std_is_kept_per_dimension.nika tests/compiler/tests/a_compiled_std_is_kept_per_dimension.stdout tests/compiler/tests/a_program_declares_the_crates_its_rust_names.nika tests/compiler/tests/a_program_declares_the_crates_its_rust_names.stdout tests/compiler/tests/lower_std_cache_follows_the_inferred_interface.nika tests/compiler/tests/lower_std_cache_follows_the_inferred_interface.stdout
Fixes: #5299

> The 34 Rust unit tests are gone and Nikaia tests stand in their place, so "The 34 Rust unit tests in crates/nikaia/tests/it/units become Nikaia tests" (#5299) is finished. It is one local commit, `7fd09e09ee`, with `Fixes #5299`.
> 
> **What works now**
> - `crates/nikaia/tests/it/units` no longer exists, and no test had to stay behind.
> - 27 `test` blocks now sit beside the Nikaia functions they test.
> - Three new programs in `tests/compiler/tests` cover the cases where the subject is a whole build:
>   - `a_program_declares_the_crates_its_rust_names`
>   - `a_compiled_std_is_kept_per_dimension`
>   - `lower_std_cache_follows_the_inferred_interface`
> - Every item on the issue's list is private or gone. No `#[doc(hidden)]` is left in the files directly under `crates/nikaia/src`.
> 
> **How I checked it**
> - `nikaia test --std` gives 397 passed and 0 failed, with all 27 new blocks among them.
> - The three programs pass under both settings, as do the neighbouring manifest and `lower-std` cache tests I ran.
> - Clippy on all targets, `fmt` and `pre-push` are green. The counts of warnings and unproved checks did not grow.
> - I did not run the remaining Rust tests in `tests/it`, only compiled them.
> - These tests move existing behaviour, so the programs also pass on the old compiler. No bug fix is involved.
> 
> **Built differently from the issue**
> - **Runtime crates:** which of them a program depends on, and what its `trace` feature turns on, is now decided in `project_settings.nika`. `runtime_features` is therefore gone rather than private.
> - **`mod baton`:** it is deleted. The text of its panic is in `emit_host.nika`.
> - **One test without a successor:** "a full slot gives its value" only checked that a filled `Option` returns its value, and its function no longer exists.
> - **Unused code removed:** the always-empty flag parameter of `Manifest::setting`, and the `changed_lines` wrapper in `project.rs`, which only a test used.
> - **One commit, not two:** the moved tests and the privatised items do not compile without each other.
> 
> **Also seen, not touched**
> - `pub fn node_gyp` and `pub fn nothing_exported` in `crates/nikaia/src/cexport.rs` have no user anywhere in `crates`.
> - `scripts/commit.nika` printed "could not update the shared index (another git holds .git/index.lock?)" after committing. `git status` was clean right after, so I did nothing about it.
> - `scripts/unproved.nika -- --check` says the compiler's count fell and `--refresh` would write it lower. I left the ledger as it is.
