Result: done
Tests: new `rt_the_runtime_config_lies_beside_the_program` passes at both settings (a draft of it gave the wrong results on `$NIKAIA_OLD`); 379 `tests/compiler` programs (`rt_`, `env_`, `ran_vars`, `lowered_digest`, `run_again`, `par_`, `process`, `nikaia_test`) passed at both settings, 0 failed; 115 `it` tests (`tasks::`, `runtime::`, `cleanup_points::`, `parallel_folds::`, `specification::`, `contracts::`) passed, 3 ignored; 9 `run_config` test blocks passed; by hand, a copied `nikaia` read the file beside itself
Gate: green
Deviation: ADR-program-path-1 D3 is amended too, because the launcher hands the file over in a new hidden variable `NIKAIA_RUNTIME_FILE`; one small new Rust function, `runtime_file_var` in `crates/nikaia/src/project.rs`, because the launcher is still Rust (for #557 / #125); the Rust tests of step 4 needed no change
Found: none
Needs: none
Changelog: A program now reads the `nikaia-runtime.toml` beside its executable (under `nikaia run` and `nikaia test`, the one beside `nikaia.toml` or the `.nika` file) and never the one in the working directory, so whoever starts a built program from another directory moves the file or sets `NIKAIA_RUNTIME_CONFIG`.
Issue: complete
Owner: none
Comment: #646, the compiler's own thread pool takes its settings from the `nikaia-runtime.toml` beside the `nikaia` binary or from `NIKAIA_RUNTIME_CONFIG`, never from the package it builds; `nikaia test` at one thread still sets that variable, so a `nikaia` started by such a test runs on one thread too
Friction: three failed lower-and-build rounds: hand-written `std` Rust named constants not lowered yet, then my new test block had type errors and a use after move that my scratch `nikaia run` had not shown; also a pre-push run cut off by my own foreground time limit
Pushed: local 3a25eedd99543b55e548f6bd1476dc4510ac80df
Commit: A program reads the nikaia-runtime.toml beside its executable, never the working directory's (Fixes #5342)
Files: crates/nikaia-compiler/src/project_test_runs.nika crates/nikaia-std/src/env.rs crates/nikaia-std/src/process.rs crates/nikaia-std/src/rt/config.rs crates/nikaia-std/src/runtime/env.nika crates/nikaia-std/src/runtime/lowered.rs crates/nikaia-std/src/runtime/lowered/env.rs crates/nikaia-std/src/runtime/lowered/run_config.rs crates/nikaia-std/src/runtime/run_config.nika crates/nikaia/src/project.rs docs/specification/30-nikaia-tooling.md docs/specification/adr/adr-303.md docs/specification/adr/adr-program-path-1.md guide/getting-started.md tests/compiler/tests/ran_vars_hold_every_read.nika tests/compiler/tests/rt_the_runtime_config_lies_beside_the_program.nika tests/compiler/tests/rt_the_runtime_config_lies_beside_the_program.stdout

> "A program reads the `nikaia-runtime.toml` beside its executable, not the one in the working directory" (#5342) is finished. It is committed locally as `3a25eedd` with `Fixes #5342`, not pushed.
> 
> **What works now**
> - A built program reads the `nikaia-runtime.toml` beside its executable and ignores one in the directory it is started from.
> - `NIKAIA_RUNTIME_CONFIG` wins over that file, and over the package's file under `nikaia run`.
> - `nikaia run` and `nikaia test` use the file beside the package's `nikaia.toml`, from any working directory. For a `.nika` file outside a package, it is the one beside that file.
> - `nikaia build` in a package with `user-pool = "x"` prints neither of the two lines.
> - `nikaia` reads only the file beside its own binary. I checked that by hand with a copy of the binary. A process started by a program does not inherit the file that program was handed.
> 
> **How I checked it**
> - The new test `rt_the_runtime_config_lies_beside_the_program` covers each point of *Done when*. A draft of it gave the wrong results on the old compiler.
> - 379 neighbouring compiler tests pass at both settings, and so do 115 Rust tests, the runtime configuration's own test blocks, clippy and the full pre-push.
> - The Rust tests that write the file (step 4) needed no change: they put it beside the binary or name it with the variable.
> 
> **How it is built**
> - The choice of file is Nikaia: `config_file` in `run_config.nika`.
> - The launcher hands the path over in a new hidden variable, `NIKAIA_RUNTIME_FILE`, next to `NIKAIA_MAIN`. I recorded it in ADR-program-path-1 as well, which the issue did not ask for.
> - ADR-303 D5, Part III 13.3b and the guide are amended.
> - The new Rust, for #557 / #125, is one small function in `project.rs` (`runtime_file_var`), because the launcher itself is still Rust.
> 
> **For the `CHANGELOG`:** an operator who starts a built program from another directory has to move the file beside the executable or set `NIKAIA_RUNTIME_CONFIG`.
> 
> **Worth knowing**
> - `nikaia test` at one thread still passes its setting through `NIKAIA_RUNTIME_CONFIG`, so a `nikaia` started by such a test also runs on one thread. That is as before, and I left it.
> - For a short time the checkout's `std` did not compile, because the Rust named constants that were not lowered yet. Another agent's build in that window may have failed for that reason.
Supervisor: 2026-12-28: auto-accepted (Result/Deviation as written)
