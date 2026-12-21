Result: done
Files: crates/nikaia-compiler/src/project_drive.nika crates/nikaia-compiler/src/lowered/project_drive.rs crates/nikaia-compiler/src/lowered.rs tests/compiler/tests/kani_compiler_runs_past_the_rustc_store.nika tests/compiler/tests/kani_compiler_runs_past_the_rustc_store.stdout
Commit: The rustc store passes Kani's compiler by, so nikaia test --kani checks the Rust just lowered
Body: The cause was the wrapper's second rustc store (ADR-021 D14), not Cargo's fingerprint: Cargo did run the wrapper, but the store had seen that exact Rust before, got a hit, and put back only the `.d` file and the binary. Kani's compiler also writes a goto model per harness (`*.symtab.out`) in the out-dir, so those stayed from the last Rust it compiled. strace showed the wrapper calling only `kani-compiler -vV`. `project_drive_rustc_outputs` now returns null for an invocation that has `--kani-compiler`, so Kani compiles run without the store. Builds without --kani are unchanged.
Fixes: #4122
Tests: new kani_compiler_runs_past_the_rustc_store (wrapper on a stand-in rustc; on the unfixed binary the second --kani-compiler compile printed `rustc reused; compiled 2`); rustc_runs_once_on_the_same_rust and rustc_store_* pass; `nikaia test --kani` on a_contract_harness_is_verified_by_kani run normal / NIKAIA_KANI_WEAKEN=pick / normal gives ok / refused / ok, with no kani-target deleted; the 4 *_kani verified tests pass under --kani; clippy -p nikaia-compiler, fmt, pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: nikaia test --kani: a build no longer reuses Kani's goto models from earlier generated Rust (the rustc store now leaves out Kani's compiler)
Issue: wrong I7: Cargo's fingerprint did rebuild the crate; the stale part was the wrapper's rustc store (ADR-021 D14), which on a hit restores only the outputs the arguments name and not Kani's per-harness goto models
Friction: none
Disk freed: none (target/nikaia-project-tests 568M, 44G free; no new cache entry over 100 MB)
Reviewed: cf24cfac9c4d1776f21f1762d1eaf0207713866e5b7ffa8fd9981b1bae6167bc
Pushed: local e3bbbb3152deb2a9e948cd5306b6e5803399d053
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhejHSW9Jcz2yNowjhH
