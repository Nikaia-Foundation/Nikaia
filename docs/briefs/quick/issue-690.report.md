Result: done
Tests: `project_target_dir_env` failed on the unfixed compiler (`the program is in target/nikaia/bin: no`) and passes on the fixed one; with `project_target_dir_choice` and `a_package_built_as_a_rust_library_is_used_by_a_rust_crate` 3 passed, 0 failed under `--both-settings`; `cargo test --test it -- foreign_runtime::` 2 passed, 3 ignored (not run); by hand `build` and `run` with `CARGO_TARGET_DIR` set both work
Gate: green
Deviation: the test extends the program `tests/compiler/tests/project_target_dir_env.nika` instead of `crates/nikaia/tests/project.rs`, since new tests are Nikaia and that test hid the defect behind an earlier build's program; the path comes from Cargo's build messages, not `CARGO_TARGET_DIR` or `cargo metadata`, since they already name it; one clause added to `30-nikaia-tooling.md`
Found: an empty `CARGO_TARGET_DIR` builds in the shared cache but drops the per-project tag from the program's name: `project_drive.nika` has `let shared = (env::var("CARGO_TARGET_DIR") ?? "") == ""`, `project_settings_program_name` has `match host.env_var("CARGO_TARGET_DIR") { null => f"{package}-{…}", else => package }`; `CARGO_TARGET_DIR= nikaia build` left `rlib/<key>/x86_64-unknown-linux-gnu/debug/aimed` with no tag, so two projects of one name could overwrite each other's program (that collision is read from the code, not tried)
Needs: none
Changelog: `nikaia build` now leaves the program at `target/nikaia/bin/<name>` also when `CARGO_TARGET_DIR` is set.
Issue: wrong I8, the driver's comment says there is no *Done when*, but the body has one; the test path it names, `crates/nikaia/tests/project.rs`, is now `crates/nikaia/tests/it/project.rs`, and new tests do not go there
Owner: none
Comment: none
Friction: `scripts/warnings.nika` on two files ran past the 120 s foreground limit, and the build had to wait for it
Pushed: local ed318295ca6939640e55a683367a5707300e3465
Commit: nikaia build leaves target/nikaia/bin/<name> with CARGO_TARGET_DIR set too (Fixes #690)
Files: crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/project_drive.rs crates/nikaia-compiler/src/project_drive.nika crates/nikaia-compiler/src/project_settings.nika crates/nikaia/src/project.rs docs/specification/30-nikaia-tooling.md tests/compiler/tests/project_target_dir_env.nika tests/compiler/tests/project_target_dir_env.stdout

> With `CARGO_TARGET_DIR` set, `nikaia build` now leaves a runnable `target/nikaia/bin/<name>` in the project (#690). It is committed locally as `ed318295`, with `Fixes #690`; nothing is left to build.
> 
> **Cause and fix:** the copy into `target/nikaia/bin/` was only made when Cargo built in the shared cache directory. It is now made every time, from the program path Cargo itself reports. `nikaia run` with the variable set starts that copy too. I also added half a sentence to the tooling specification (`docs/specification/30-nikaia-tooling.md`).
> 
> **How I checked it**
> - **By hand:** before the fix, a fresh project had no `target/nikaia/bin` at all. Afterwards the program is there and runs, with both `build` and `run`.
> - **Test:** `project_target_dir_env` already ran a program from that path, but it passed because an earlier build in the same test had left one there. It now deletes that directory and changes the source first. It fails on the old compiler and passes on the new one, under both settings.
> - **Other checks:** the two neighbouring program tests, clippy and pre-push are green. In the Rust `foreign_runtime` suite, 2 tests passed and 3 are marked ignored, so those did not run.
> 
> **Different from the issue**
> - The test is a `.nika` program in `tests/compiler/tests/`, not a Rust test in `project.rs`, because new tests are written in Nikaia.
> - I did not need `cargo metadata`, since Cargo's build messages already name the path.
> 
> **Something else that is broken (not fixed):** `CARGO_TARGET_DIR` set to an empty string counts as unset when choosing the build directory, but as set when naming the program:
> 
> ```
> project_drive.nika:     let shared = (env::var("CARGO_TARGET_DIR") ?? "") == ""
> project_settings.nika:  match host.env_var("CARGO_TARGET_DIR") { null => f"{package}-{tag}", else => package }
> ```
> 
> `CARGO_TARGET_DIR= nikaia build` therefore builds in the shared cache as plain `debug/aimed`, without the per-project tag. I saw that file name in the cache. Two projects with the same name built this way could overwrite each other's program; I did not try that case.
Supervisor: 2026-12-28: auto-accepted (Result/Deviation as written)
