Result: done
Files: crates/nikaia-std/src/rt/mod.rs crates/nikaia-std/src/par.rs crates/nikaia-std/src/lock.rs crates/nikaia-std/src/task/moved.rs crates/nikaia-std/src/tasks.rs crates/nikaia-std/Cargo.toml crates/nikaia-std/src/runtime/lowered.rs crates/nikaia-compiler/src/cexport.nika crates/nikaia-compiler/src/sysroot_package.nika crates/nikaia-compiler/src/lowered/cexport.rs crates/nikaia-compiler/src/lowered/sysroot_package.rs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/logic/lowered.rs crates/nikaia-compiler/src/lowered/logic/lowered/sv_simplex.rs
Commit: ADR-proof-kani-v1 D4, ADR-platform-layer-v1: one primitive catches a panic, `rt::caught`, and under cfg(kani) it runs the body directly
Changelog: Kani: every panic the runtime and the emitted code catch goes through one platform primitive, `nikaia_std::rt::caught`, which under `cfg(kani)` runs the body directly (Kani compiles no `catch_unwind`; a panic stays Kani's failed check); without `cfg(kani)` it is `catch_unwind` as before.
Part: #4167
Reviewed: e68f311a4a02fbb8ecbeac33428604cb86dde021894309db0e90298d1310da8e
Pushed: local ccd06262c98a6c9024032594521e8304ae5dc39c
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhejHSW9Jcz2yNowjhH
