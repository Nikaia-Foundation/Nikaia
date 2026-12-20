Result: done
Files: crates/nikaia/src/project.rs crates/nikaia-std/src/compiler/project_drive.nika crates/nikaia-std/src/compiler/lowered/project_drive.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/project_target_dir_env.nika tests/compiler/tests/project_target_dir_env.stdout
Commit: The Rust host hands the target directory through as NIKAIA_TARGET_DIR (ADR-platform-layer-v1 D2, D5, D7 item 2; ADR-raw-sinks-1 D17.6)
Body: project.rs gains `cargo_target_dir(project, manifest, shared)`: the rlib_cache tree when shared, else Cargo's own unasked choice (`CARGO_TARGET_DIR` resolved against where the tools start, else `target` beside the manifest). `make_cargo` calls it and keeps `sweep_programs` and its `None` for the unshared case. `ProjectDriveHost::target_dir` hands it through, and `project_drive_cargo_env` (now taking the manifest) pushes `NIKAIA_TARGET_DIR` beside `NIKAIA_GEN_DIR`. Rust added (ADR-platform-layer-v1 D6, for #557 / #125): the accessor `DriveHost::target_dir` (one call, D2) and `cargo_target_dir`, which is the choosing Rust that stays until the outer build moves.
Fixes: #2482
Pushed: local cb55f2c1e01ab5af30f48dc663ee382adccc8d55
Tests: new project_target_dir_env passes; on $NIKAIA_OLD it failed (`NIKAIA_TARGET_DIR is it: no ()` in both cases); an_unchanged_build_starts_no_cargo and rustc_store_reads_only_below_the_generated_sources pass; cargo test --lib project:: 10 passed; clippy -D warnings clean; lower-std fixpoint holds; pre-push green
Gate: green
Deviation: the accessor is `sync throws`, not `sync`: the shared case calls `settings.cpu_key()?`, which can fail, and the issue's signature would have had to unwrap it
Deviation: the caller at line 985 is unchanged: it calls `make_cargo` with its own `check_env` and the wrapper switched off (`RUSTC_WORKSPACE_WRAPPER` empty), never `project_drive_cargo_env`, so no wrapper exists there to read the variable
Found: none
Needs: none
Changelog: The wrapper learns the directory Cargo builds in: `NIKAIA_TARGET_DIR`, set beside `NIKAIA_GEN_DIR`, names the shared cache tree or the `CARGO_TARGET_DIR` a build asked for.
Issue: wrong I7: the unshared case on the `project_drive_cargo_env` path only happens when `CARGO_TARGET_DIR` is set (`shared = CARGO_TARGET_DIR empty`), so Cargo builds in `CARGO_TARGET_DIR`, not in `<manifest dir>/target`; wrong I7: the issue says line 985 is a caller of `project_drive_cargo_env`, but it only calls `make_cargo`
Owner: none
Comment: none
Friction: none
Disk freed: none; target/nikaia-project-tests 1.6G, / 12G free, no new cache entry over 100 MB
Reviewed: e1be29fd5d0ba0b380fa4e3b8c80c602c012f07a9f3b6aca6b0bd74fe0eb3e22
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
Supervisor: 2026-11-21: auto-accepted (Result/Deviation as written)
