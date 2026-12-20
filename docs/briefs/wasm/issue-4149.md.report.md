Result: done
Files: crates/nikaia-compiler/src/cexport.nika crates/nikaia-compiler/src/check_extern.nika crates/nikaia-compiler/src/emit_build.nika crates/nikaia-compiler/src/project_check.nika crates/nikaia-compiler/src/project_drive.nika crates/nikaia-compiler/src/project_settings.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/cexport.rs crates/nikaia-compiler/src/lowered/check_extern.rs crates/nikaia-compiler/src/lowered/emit_build.rs crates/nikaia-compiler/src/lowered/project_check.rs crates/nikaia-compiler/src/lowered/project_drive.rs crates/nikaia-compiler/src/lowered/project_settings.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia-std/src/rt/mod.rs crates/nikaia/src/emit/mod.rs crates/nikaia/src/main.rs crates/nikaia/src/project.rs crates/nikaia/tests/it/errors_lowering.rs crates/nikaia/tests/it/send.rs crates/nikaia/tests/it/project.rs crates/orchestrator/src/project.rs tests/compiler/tests/wasm_entry_point_that_prints_is_refused.nika tests/compiler/tests/wasm_entry_point_that_prints_is_refused.stdout tests/compiler/tests/wasm_library_exports_its_entry_points.nika tests/compiler/tests/wasm_library_exports_its_entry_points.stdout tests/compiler/tests/wasm_program_is_refused_naming_the_library_artifact.nika tests/compiler/tests/wasm_program_is_refused_naming_the_library_artifact.stdout
Commit: A c-library for wasm32-unknown builds <package>.wasm with _alloc and _free (ADR-284 D22, D23, D36)
Body: Target::unbuildable(library) lets a wasm32 c-library through and refuses a program naming `artifact = "c-library"`; the crate is a cdylib on nikaia-std without default features, `--cfg getrandom_backend="custom"`, panic=abort, Sequential; NK1404 (ext_memory_only, check_extern.nika) refuses an entry point that pauses (D24's bridge) or touches stdout/file/clock/... naming target, resource and call; cexport emits `<prefix>_alloc`/`_free` and no `_set_allocator` on a module, no `.h`; `library:` names `<package>.wasm`. rt::start no longer installs the I/O threads on wasm32-unknown: their drain called Instant::now and trapped in `_shutdown`.
Fixes: #4149
Tests: 3 new tests/compiler programs pass, each FAILED on the unfixed binary 4bbba0584 (old wasm refusal); it a_machine_the_toolchain/the_manifest_becomes/the_target_decides/c_library:: ok; --lib emit:: project:: and orchestrator --lib ok; a_c_export_lends..., a_binding_carries... ok; clippy -D warnings clean; lower-std fixpoint.
Gate: green
Deviation: the NK1404 tests print the check's refusal to `.stdout` from a child `nikaia check` in a scratch project (a test program cannot set its own target), not a `.stderr`; the node test prints `skipped: ...` in one line where node or the target is missing, which then differs from its `.stdout`.
Found: none
Needs: none
Changelog: WebAssembly libraries: `target = "wasm32-unknown"` with `artifact = "c-library"` builds `target/nikaia/c-library/<package>.wasm`, a module with no imports exporting the entry points, `<prefix>_alloc` and `<prefix>_free`; an entry point that prints, reads files or pauses is refused with NK1404 at its declaration (ADR-284 D36).
Issue: met I1-I13; *To build* item 2's profile from `[build.wasm32-unknown]` already existed (project.rs `[build.<target>]`).
Comment: #557 Rust added by #4149: project.rs (Settings::memory_only, CheckHost::memory_only, WasmLibrary crate kind, wasm runtime_dependencies), orchestrator CrateKind::WasmLibrary, main.rs unbuildable(library), nikaia-std rt::start cfg skipping install_io on wasm32-unknown.
Friction: `nikaia check` with no FILE argument fails with clap's "required arguments were not provided", which the first test run blessed before I saw it.
Reviewed: 4afb763283658be738ab0759bc4361e9522066700358c9f9581ca4f58db23941
Pushed: local 0e3086d9c725e31170edb2b0e7439b74b40f46cb
Disk freed: none; target/nikaia-project-tests 1.9G, / 43G free of 252G; no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDuaBq79iLDvmojLDGR
Supervisor: 2026-12-19: auto-accepted (Result/Deviation as written)
