Result: done
Tests: `a_file_is_proved_once_beside_other_packages` failed on the old compiler and passes on the final build with `--both-settings`; 189 related tests (packages, directories, trust, `WORK` counts; `drive_*` left out) passed at both settings before the `WALK_VERSION` raise, and 224 (filters `proved_once`, `walk`, `fixpoint`, `director`) after it; `tests/language` from nothing went from 159 walks to 126 against 128 flat, counted before the `WALK_VERSION` raise and not again; full suite not run
Gate: red, `badges` and `version` in `push --since ef5831cdf7`, both only for `out of date in assets/badges/: self-hosted.svg`, which is the driver's; every other check that ran is green, clippy and fmt clean
Deviation: the fix commit 2c1476fec6 landed before pre-push had finished on its final content, because my chained command went on to the commit when I stopped the check; I ran the gate on it afterwards. `WALK_VERSION` was raised from 99.1 to 100.0, which the issue does not name, because the `walk-version` check asks for it and a walk may now prove less. One existing Rust call in `crates/nikaia/src/project.rs` passes the new parameter
Found: after a run of the test `drive_package`, which puts a stand-in `rustc` on `PATH`, line 3 of `~/.cache/nikaia/run-plain-bundle/9692343ced7fbafa/built` named `.../1-drive_package/nikaia-scratch-5269-0-67739044/work/bin` as the toolchain's library directory, and scripts newly built by `nikaia run` failed with `error while loading shared libraries: libstd-dc79d3ab749be42b.so: cannot open shared object file: No such file or directory`; likely cause, not proven: `target_libdir()` in `crates/nikaia/src/comptime_run.rs` takes whatever `rustc --print target-libdir` answers; the record renewed itself once I removed the leftover directory
Needs: none
Changelog: A clean build of a program with several packages or directories no longer proves the same file again for each step, so it does less work; a few list accesses that rest on `pub` fields of a directory's types may now stay checked and be warned of (`NK1316`), and a type named without its directory is reported as `NK1135`.
Issue: complete
Owner: none
Comment: none
Friction: the shared cache poisoned by my own `drive_package` test run blocked the pre-push and commit scripts, and my stopping that test run cost a rerun of its tests
Pushed: local 2c1476fec629b36cb5a208ac3d1b0fc70f219f05
Commit: Each file of a program of several packages is proved once (Fixes #6242)
Files: tests/compiler/directory_packages/proved_once/app/nikaia.toml tests/compiler/directory_packages/proved_once/app/src/ahead/eight.nika tests/compiler/directory_packages/proved_once/app/src/main.nika tests/compiler/directory_packages/proved_once/app/src/quarter.nika tests/compiler/directory_packages/proved_once/app/src/sub/twice.nika tests/compiler/directory_packages/proved_once/app/src/whole/seven.nika tests/compiler/directory_packages/proved_once/lib/nikaia.toml tests/compiler/directory_packages/proved_once/lib/src/lib.nika tests/compiler/tests/known/a_file_is_proved_once_beside_other_packages.nika tests/compiler/tests/known/a_file_is_proved_once_beside_other_packages.stdout crates/nikaia-compiler/src/bounds_proven.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/bounds_proven.rs crates/nikaia-compiler/src/lowered/modules.rs crates/nikaia-compiler/src/lowered/project_members.rs crates/nikaia-compiler/src/modules.nika crates/nikaia-compiler/src/project_members.nika crates/nikaia/src/bounds_run.nika crates/nikaia/src/contracts.nika crates/nikaia/src/lowered.rs crates/nikaia/src/lowered/bounds_run.rs crates/nikaia/src/lowered/contracts.rs crates/nikaia/src/lowered/trust.rs crates/nikaia/src/project.rs crates/nikaia/src/trust.nika tests/compiler/tests/a_file_is_proved_once_beside_other_packages.nika tests/compiler/tests/a_file_is_proved_once_beside_other_packages.stdout
Fixes: #6242

> #6242 is fixed: a clean build of a program with several packages now proves each file once. It's committed locally as `253eba7dd7` (the known defect) and `2c1476fec6` (`Fixes #6242`).
> 
> **Results**
> 
> | Clean build | Before | Now |
> |---|---|---|
> | `tests/compiler/directory_packages/proved_once` | `main.nika` 4 `WORK` lines, `twice.nika` 2 | 1 for every file |
> | `tests/language` | 159 lines, 36 files more than once | 126 lines, 7 files more than once |
> | `tests/language`, flat layout | – | 128 lines |
> 
> - **Files still proved more than once:** the flat layout repeats four of the seven too. Two of the others are build-time runs, and `nullable` has a line from a different pass.
> - **Measurement:** I took the `tests/language` counts before the final `WALK_VERSION` change and didn't repeat them. The regression test passes on the final build.
> 
> **Causes**
> 1. **`bounds_run.nika`, `bounds_alike`:** the check asked its questions with every package's files, while the inference used only its own package's.
> 2. **`modules.nika`, `dependency_ledgers`:** a directory was handed ledgers of directories placed after it. In `project_members.nika`, a directory named only by a path, such as `whole::seven()` without a `use`, was not ordered before its caller; now it is.
> 3. **`contracts.nika`, `infer_panics`:** the trust check inferred and proved every package a second time.
> 
> **Tests**
> - The known defect failed on the old compiler, and `nikaia test --known` then moved it into `tests/`.
> - 189 related tests passed at both settings.
> - After the `WALK_VERSION` change, 224 tests on walks, directories and the proof book passed too.
> - Clippy and formatting are clean.
> - The fix commit landed before the full pre-push checks had finished. I ran them on it afterwards: all green except `badges` and `version`, both only because `self-hosted.svg` is out of date, which the driver updates.
> 
> **Changes you might not expect**
> - **`WALK_VERSION` is now 100.0** (was 99.1), because some walks may prove less than before. All kept walks are redone once.
> - **More `NK1316` warnings are possible:** list indices that rest on `pub` fields of a directory's types may now stay checked.
> - **`NK1135` is now reported in one more case:** a type named without its directory, which got past the check before but never compiled.
> - **Rust:** one existing call in `project.rs` passes the new parameter.
> 
> **Also broken, not fixed**
> - **A test can poison the shared cache.** `drive_package` puts a stand-in `rustc` on `PATH`. The compiler then recorded that stand-in's directory as the toolchain's library directory in `~/.cache/nikaia/run-plain-bundle/*/built`.
> - **Effect:** every script `nikaia run` built after that failed with `libstd-….so: cannot open shared object file`.
> - **Likely cause:** `target_libdir()` in `comptime_run.rs` takes whatever `rustc --print target-libdir` answers, and the record is accepted if that directory exists.
> - **State now:** I deleted the test's leftover directory and the compiler renewed the record, but it can happen again.
