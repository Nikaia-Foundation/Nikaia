Result: done
Files: crates/nikaia-compiler/src/project_drive.nika crates/nikaia-compiler/src/lowered/project_drive.rs crates/nikaia-compiler/src/lowered.rs tests/compiler/tests/nikaia_run_without_cargo_says_what_is_missing.nika tests/compiler/tests/nikaia_run_without_cargo_says_what_is_missing.stdout
Commit: nikaia run and build: a cargo not found says what is missing
Body: project_drive_cargo_failed (project_drive.nika) builds the refusal of a cargo process::run could not start, for both project_drive_cargo_messages and project_drive_cargo_run: io::IoError::NotFound adds the line "Nikaia builds through the Rust toolchain, and `cargo` was not found on the PATH. Install Rust with rustup, or add `~/.cargo/bin` to the PATH." (Part III, Prerequisites); every other error keeps today's single line. The test runs a nested `nikaia run` with an empty PATH (no CARGO: not-found case) and with an empty PATH plus CARGO naming a non-executable file (permission denied, unchanged message); the PATH must be empty in both since a program without dependencies is built by rustc directly when rustc is found, and cargo never starts. nikaia fmt also re-indented one closing brace in project_drive_ran (HEAD was not in fmt's style there).
Fixes: #4052
Tests: new tests/compiler/tests/nikaia_run_without_cargo_says_what_is_missing passes on target/fast/nikaia and failed on $NIKAIA_OLD (4db4d92f, the added line missing); probe by hand `env -u CARGO PATH=/usr/bin:/bin nikaia run hi.nika` prints "Error: running `cargo build`: no such file or directory: cargo" then the added line, exit 1; `CARGO=notexec` with an empty PATH prints "Error: running `cargo build`: permission denied: .../notexec" alone; pre-push green (expectations 929 tests green); lower-std fixpoint clean; no Rust written by hand, so no clippy
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: `nikaia run` and `nikaia build` without `cargo` on the PATH now say that Nikaia builds through the Rust toolchain and how to install it or put `~/.cargo/bin` on the PATH; other failures to start cargo read as before.
Issue: complete
Friction: a test's `CARGO` naming a non-executable file still ran the program (exit 0) because a dependency-free program is built by rustc found outside the PATH; only an empty PATH as well reaches cargo, which cost four test rounds
Disk freed: none (target/nikaia-project-tests absent; disk 53G free of 252G; no new cache entry over 100 MB)
Reviewed: b4e99ce8c0a71c64cedd4c823beb0212024d1b2122e63f9f4b105354dec719d4
Pushed: local e3ae4af6bec98b3aa304ef17ea77aef2e5100c00
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhf7BpkQqdgexnBTF1S
