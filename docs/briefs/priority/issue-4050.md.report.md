Result: done
Files: crates/nikaia-compiler/Cargo.toml crates/nikaia-std/Cargo.toml crates/nikaia/Cargo.toml crates/nikaia/src/emit/mod.rs crates/nikaia/tests/it/traits.rs crates/orchestrator/Cargo.toml crates/orchestrator/src/project.rs crates/unsafe/byte-blocks/Cargo.toml crates/unsafe/byte-window/Cargo.toml crates/unsafe/c-boundary/Cargo.toml crates/unsafe/c-text/Cargo.toml crates/unsafe/checked-text/Cargo.toml crates/unsafe/child-usage/Cargo.toml crates/unsafe/crc32c/Cargo.toml crates/unsafe/file-ring/Cargo.toml crates/unsafe/float-lanes/Cargo.toml crates/unsafe/joined-borrow/Cargo.toml crates/unsafe/low-bits/Cargo.toml crates/unsafe/moved-task/Cargo.toml crates/unsafe/polled/Cargo.toml crates/unsafe/privileged-start/Cargo.toml crates/unsafe/proven-index/Cargo.toml crates/unsafe/quit-signal/Cargo.toml crates/unsafe/ref-or-box/Cargo.toml crates/unsafe/sha256-ni/Cargo.toml crates/unsafe/shared-bytes/Cargo.toml crates/unsafe/task-block/Cargo.toml crates/unsafe/tether/Cargo.toml crates/unsafe/text-key/Cargo.toml docs/specification/30-nikaia-tooling.md docs/specification/adr/README.md docs/specification/adr/adr-288.md docs/specification/adr/adr-305.md guide/getting-started.md rust-toolchain.toml scripts/check-floor.sh
Commit: The Rust floor is 1.96, measured by hand (ADR-305)
Body: Measured on 2026-12-18 at 754825d10 with `cargo +V check --release -p nikaia`: 1.93.0 and 1.95.0 fail (226 errors in nikaia-compiler's lowered code, E0308 `expected &[str], found &List<Text>` at `proven::read(&rust, 0)` in project_drive.rs:340, plus E0277 `str` unsized), 1.96.0 and 1.97.0 pass; `cargo +1.96.0 build --release -p nikaia --target-dir target/floor` builds (4m21s), and that binary under RUSTUP_TOOLCHAIN=1.96.0 runs a hello world (prints `hello`, exit 0); under 1.95.0 it refuses before cargo: `this toolchain is rustc 1.95, and the Rust this compiler emits needs 1.96 or newer.` RUST_FLOOR, all 26 `rust-version` lines, the guide (now saying the floor is measured by hand while the CI job is off, so current stable is the safe choice), Part III Prerequisites, ADR-305 (title, D1, D3, D7, dated note under D2), ADR-288 D27, the ADR index and rust-toolchain.toml's comment name 1.96. Also fixed in the floor's area: scripts/check-floor.sh named the removed crate `nikaia-logic` (gone since the logic layer moved to Nikaia) and missed `nikaia-compiler`, the crate that fails; and the toolchain refusal's reason (`-> impl Future` "stable from {floor}", false since 1.75) now says the floor is the measured oldest Rust (ADR-305).
Fixes: #4050
Tests: it traits::the_rust_floor_is_one_constant_and_this_toolchain_clears_it passes; orchestrator --lib project:: 12 passed; 1.96.0 release build + hello world run; 1.95.0 refused before cargo; clippy -D warnings clean; pre-push green (expectations 929 tests)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: The Rust floor is 1.96 — Nikaia's compiler did not build with Rust 1.88 to 1.95, though the guide promised 1.88; the floor, measured by hand while CI's floor job is off, is now 1.96 in every manifest, the emitter's `rust-version`, the guide, Part III and ADR-305, and an older toolchain is refused before `cargo` runs (#4050).
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: target/floor 826M and toolchains 1.93.0, 1.95.0, 1.96.0, 1.97.0 removed; target/nikaia-project-tests 447M; / 50G free; no new cache entry over 100 MB
Reviewed: 38774e9ad8a43baa523c1ee6d7d18c6d9ece349e8312cb56fb34ed0a98ec357d
Pushed: local 3aa49460635a000860515ee15588ddf607768c85
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhf7BpkQqdgexnBTF1S
