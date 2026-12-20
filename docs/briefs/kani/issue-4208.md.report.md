Result: done
Files: crates/nikaia-compiler/src/project_drive.nika crates/nikaia-compiler/src/lowered/project_drive.rs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/nikaia.proofs
Commit: nikaia test --kani hands Kani the lowered Rust as a plain crate, with no wrapper
Body: `project_drive_cargo_kani` now writes `kani-crate/` beside the generated workspace (root Cargo.toml and Cargo.lock copied, each member's manifest with its `[lib]`/`[[bin]]` path moved from the `.nika` file to `src/<crate>.rs`, which holds the member's lowered Rust) and runs `cargo kani` on it with RUSTC_WORKSPACE_WRAPPER, RUSTC_WRAPPER, NIKAIA_RUSTC_WRAPPER removed and none of the wrapper's variables set. Files are written only when they differ, so Cargo rebuilds exactly a crate whose Rust changed (keeps the #4122 store fix: `kani_compiler_runs_past_the_rustc_store` passes). No new Rust.
Fixes: #4208
Tests: `nikaia test --kani --project tests/compiler --filter kani` 14 passed under Kani 0.68.0; by hand, `RUSTC_WORKSPACE_WRAPPER="" cargo kani` on a test place's kani-crate (what Kani main's drop_rustc_wrappers sets) verified 3 of 3 harnesses; clippy, cargo fmt and pre-push (expectations 972) green. No new test: the existing kani tests run the new path, and none can make Kani 0.68.0 drop the wrapper.
Gate: green
Deviation: the check under Kani main 9bf41c8 was not run with that build (only 0.68.0 is installed, and a git revision of Kani has no release bundle). It was simulated on 0.68.0 by setting RUSTC_WORKSPACE_WRAPPER empty, which is exactly what drop_rustc_wrappers does.
Found: none
Needs: none
Changelog: `nikaia test --kani` gives Kani the Rust the build lowered as a plain crate (`target/nikaia/build/kani-crate`) and runs it with no rustc wrapper, so Kani releases after 0.68.0, which clear RUSTC_WORKSPACE_WRAPPER, still verify the tests.
Issue: complete
Comment: #4208 Built: the Kani step writes `build/kani-crate` (each member's lowered Rust as `src/<crate>.rs`) and runs `cargo kani` there with no wrapper. All 14 kani tests pass on 0.68.0, and a by-hand run with RUSTC_WORKSPACE_WRAPPER="" (Kani main's setting) verifies too. A run on a real Kani main build is still open.
Friction: none
Disk freed: none (target/nikaia-project-tests 767M, 35G free)
Reviewed: 387f282d8af2687b36ffc1931581a77ce8d26327297b1b85e13f99dd618c898a
Pushed: local b71a0536a26582167f1ae88c460ede6b6859bc98
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhejHSW9Jcz2yNowjhH
Supervisor: 2026-12-20: auto-accepted (Result/Deviation as written)
