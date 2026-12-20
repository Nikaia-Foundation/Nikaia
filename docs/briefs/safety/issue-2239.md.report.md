Result: done
Files: Cargo.lock crates/nikaia-std/Cargo.toml crates/nikaia-std/src/compiler/emit_contracts.nika crates/nikaia-std/src/compiler/emit_entry.nika crates/nikaia-std/src/compiler/emit_state.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/emit_contracts.rs crates/nikaia-std/src/compiler/lowered/emit_entry.rs crates/nikaia-std/src/compiler/lowered/emit_state.rs crates/nikaia-std/src/env.rs crates/nikaia-std/src/runtime/env.nika crates/nikaia-std/src/runtime/lowered.rs crates/nikaia-std/src/runtime/lowered/env.rs crates/nikaia/src/contracts/mod.rs crates/nikaia/src/emit/mod.rs docs/specification/30-nikaia-tooling.md crates/unsafe/privileged-start/Cargo.toml crates/unsafe/privileged-start/Cargo.lock crates/unsafe/privileged-start/README.md crates/unsafe/privileged-start/src/lib.rs tests/compiler/tests/a_privileged_start_ends_before_main_unless_untrusted.nika tests/compiler/tests/a_privileged_start_ends_before_main_unless_untrusted.stdout
Commit: A privileged start ends before main unless the environment is untrusted (ADR-397 D3), the check in crates/unsafe/privileged-start
Body: New crate crates/unsafe/privileged-start (ADR-218): privileged() -> bool, getauxval(AT_SECURE) on Linux/Android, issetugid() on macOS/FreeBSD/OpenBSD/NetBSD, false elsewhere; both declared extern "C", no dependency; README argues both unsafe calls, Miri ignores the one test (no foreign functions). nikaia-std depends on it; env.rs stop_a_privileged_start() (Rust: the exit happens before any main, so no process::Exit) writes runtime/env.nika privileged_start_line(program) (Nikaia, the line) on stderr and exits 1. emit_entry.nika entry_point emits `nikaia_std::env::stop_a_privileged_start();` right after the panic-hook line, before the command-line read, unless EmitState.environment_untrusted, carried from EmitContractsBuild, filled in emit/mod.rs from the ADR-397 D4 switch already set by Settings (contracts::environment_is_untrusted getter). Rust added (#557/#125): the crate (~90 lines), env.rs stop_a_privileged_start (~15 lines), the getter (4 lines), one field line in emit/mod.rs. Spec 30-nikaia-tooling.md std::env names the crate; ADR-218 keeps no list of crates.
Fixes: #2239
Pushed: local 69aff6b75b721e6fe24531c9040a52556dfa000a
Tests: new tests/compiler/tests/a_privileged_start_ends_before_main_unless_untrusted (lowered entry: 1 stop by default and at --environment=operator, 0 at --environment=untrusted and [build] environment="untrusted"; both start plainly) passes; fails on the before binary (0 stop everywhere); env_var, an_environment_variable_is_the_operators_unless_a_host_fills_it green; nikaia --lib contracts:: emit::, crate cargo test/clippy/fmt green; lower-std fixpoint unchanged; clippy, pre-push green. Hand check in this container: built app with environment="operator" chown nobody + chmod u+s started by root -> the line, exit 1; same with setcap cap_net_bind_service+ep started by nobody -> exit 1; environment="untrusted" setuid -> main ran, exit 0; plain starts exit 0. CI cannot make a setuid start.
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A program started with more rights than its caller (setuid, setgid, file capabilities) ends before main with one line on stderr and exit status 1, unless its manifest declares [build] environment = "untrusted" (ADR-397 D3); the question is asked by the new crate crates/unsafe/privileged-start
Issue: wrong I3: To build says child-usage declares its libc call extern "C" with no libc dependency, but child-usage depends on libc; the new crate declares getauxval/issetugid itself as asked
Owner: none
Comment: #2216 D3 built under #2239: an operator build's main stops a privileged start (crates/unsafe/privileged-start); checked by hand with setuid and a file capability.
Friction: none
Disk freed: crate target/ and scratch apps deleted; target/nikaia-project-tests 349M, / 16G free
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
Reviewed: 58e444004d974f1c5835829c56d1a3a880f37c2d2a29bf6abde1c46caa67f6b6
