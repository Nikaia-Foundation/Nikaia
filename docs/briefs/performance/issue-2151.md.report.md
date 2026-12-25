Result: done
Files: crates/nikaia-std/src/compiler/comptime_bundle.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/comptime_bundle.rs crates/nikaia/src/comptime_run.rs tests/compiler/tests/a_cached_comptime_asks_no_toolchain.nika tests/compiler/tests/a_cached_comptime_asks_no_toolchain.stdout
Commit: A check asks rustc nothing while the toolchain's stamp is unchanged
Body: New `comptime_bundle_toolchain` (comptime_bundle.nika) keeps `rustc -vV` (and `--version`, its first line) in `user_cache_dir()/toolchain/<stamp digest>` with a stamp of RUSTC, RUSTUP_TOOLCHAIN, RUSTUP_HOME, CARGO_HOME, HOME, every `rustc` on PATH, rustup's settings.toml and toolchains dir, where the tools start and each rust-toolchain(.toml) upwards (size, mtime, inode), plus the recorded sysroot, its bin/rustc and lib; on a moved stamp it asks `--print sysroot` then `-vV`. Rust `comptime_run::toolchain()` and `BundleHost::rustc_version` read it once per process, so the version is now of `RUSTC` first, the same compiler as `-vV`; `orchestrator::project::rustc_version` and its callers (project build, run_fast) are unchanged and still ask once per process. Probed by hand: RUSTUP_TOOLCHAIN, RUSTC, a rust-toolchain.toml above where the tools start, a touched settings.toml and wrapper each re-ask; a return to an earlier state reads that state's file. Added Rust: none beyond replacing the two OnceLock bodies with a `toolchain_answers()` OnceLock around the Nikaia function.
Fixes: #2151
Tests: new a_cached_comptime_asks_no_toolchain passes and failed on the before binary (`second check asked rustc: 2`); tests/compiler --filter comptime 21 passed; cargo test --lib comptime_run:: matches 0 tests; clippy -D warnings clean; cargo fmt; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A check whose comptime answers are on disk starts no rustc: the toolchain's answers are kept under the user cache with a stamp of what selects the toolchain, read with a few stat calls (#2151).
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none (target/nikaia-project-tests 2.0G, / 7.1G free, no new entry over 100 MB)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Reviewed: 09bfdea6a010138ba29030f2eedb52cf7f2776af8a0312cc534ed1802263d653
Pushed: local 33c8fd7816421dfb99e8099574c3fcddfd01e8b8
