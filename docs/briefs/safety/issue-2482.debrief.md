1. **Most time:** the build cycle and the two cold test runs (the test does a real Cargo build twice), not looking things up. The turn I could have saved was a test assertion with a wrong glob (`own/*/aimed*`), which cost a re-bless.
2. **What I looked up:** how a test can see the env the wrapper gets. The answer was a `CARGO` shim, as in `an_unchanged_build_starts_no_cargo.nika`, plus where the `Cargo` struct lives (`crates/orchestrator/src/project.rs`) and how it passes `--target-dir`. I also had to read when `shared` is false.
3. **Checks run:** the cycle (fixpoint held), the new test plus its fails-before run on `$NIKAIA_OLD`, two neighbouring tests, `--lib project::`, clippy, fmt, pre-push. None was wasted.
4. **One change:** the issue's test item should name a model test, here the `CARGO` shim of `an_unchanged_build_starts_no_cargo`, because the program's own env never sees the wrapper's variables.
5. **What the issue lacked:**
   - `wrong I7`: "otherwise none, which is Cargo's default `<manifest dir>/target`" is false on this path. `shared` is false only when `CARGO_TARGET_DIR` is set, so Cargo builds there.
   - `wrong I5`: it names line 985 as a caller of `project_drive_cargo_env`, but that line only calls `make_cargo`, and with the wrapper switched off.
   - `rules-gap`: the accessor signature is written `sync` while its value can fail (`cpu_key()?`). No rule asks an issue to check whether a host call it specifies can fail.
   - `knowledge: Tests and the gate | a test sees what the outer build hands Cargo and the wrapper only through a `CARGO` shim script that logs its args and env, then execs `$REAL_CARGO``.
6. Fact: Tests and the gate | The env from `project_drive_cargo_env` reaches Cargo and the rustc wrapper, never the built program, so a test of it needs a `CARGO=<shim>` that logs `$NIKAIA_*` and `--target-dir`, as `project_target_dir_env.nika` does.
   Fact: Core | In `project_drive.nika`, `shared` means `CARGO_TARGET_DIR` is unset or empty; an unshared build always has `CARGO_TARGET_DIR` set, and Cargo gets no `--target-dir` then.
7. Fact: CI and caches | The target dir is chosen in `cargo_target_dir` (`crates/nikaia/src/project.rs`), used by `make_cargo` and `DriveHost::target_dir`, and handed to the wrapper as `NIKAIA_TARGET_DIR` (2026-11-21, cb55f2c1).
   Fact: CI and caches | `project_target_dir_env` makes two cold Cargo builds in a fresh `NIKAIA_CACHE_DIR`; with it, `target/nikaia-project-tests` stood at 1.6G (2026-11-21, cb55f2c1).
