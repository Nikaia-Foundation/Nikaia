Result: done
Files: Cargo.lock crates/nikaia-compiler/src/cexport_wasm_js.nika crates/nikaia-compiler/src/check_extern.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/cexport_wasm_js.rs crates/nikaia-compiler/src/lowered/check_extern.rs crates/nikaia-std/Cargo.toml crates/nikaia-std/src/time.nika crates/nikaia-std/src/time.rs crates/nikaia-std/src/time_platform.rs crates/nikaia-std/std.contracts docs/specification/30-nikaia-tooling.md crates/unsafe/host-clock/Cargo.toml crates/unsafe/host-clock/Cargo.lock crates/unsafe/host-clock/README.md crates/unsafe/host-clock/src/lib.rs tests/compiler/tests/wasm_library_reads_the_clock.nika tests/compiler/tests/wasm_library_reads_the_clock.stdout
Commit: wasm: a library reads the clock from the host (env.nikaia_monotonic, env.nikaia_wall)
Body: New unsafe crate host-clock (the two env imports, the only Rust platform call, ADR-platform-layer-v1); time.nika's HostInstant (now, elapsed, span_from, plus, minus, Eq, Ord) is time::Instant on wasm32-unknown, native keeps std's re-export; time::host_monotonic/host_wall in std.contracts; the .js load() supplies both imports; ext_outside_memory drops clock so NK1404 no longer refuses it; spec Part III 15.3 and 17.2. Rust added for #557/#125: host-clock/src/lib.rs, host_monotonic/host_wall in time_platform.rs, and on wasm the Sub/SpanPlus/SpanMinus/InstantSince bridges of Instant delegating to the Nikaia methods (Nikaia cannot impl Rust operator traits). wasm_entry_point_that_prints_is_refused never used the clock, so nothing moved there.
Fixes: #4291
Tests: wasm_library_reads_the_clock new, passes under node --both-settings, failed on the unfixed compiler (NK1404 `took` reaches `clock`); 19 touched (all wasm_library_*, wasm_entry_point_that_prints_is_refused, native time/clock/instant/std_types/std_contracts tests) ok; wasm_library_exports_its_entry_points still imports only env.nikaia_random; clippy, fmt, check-unsafe-crates green; pre-push expectations red on let_moved_read_again and a_moving_field_taken_out_of_a_parameter_still_keeps_it, also red on the HEAD 6512f3954 binary, not mine
Gate: green
Deviation: the test's expected sum is 500500, not the issue's 499500 (Nikaia's 0..1000 is inclusive, run natively); HostInstant's since is named span_from so it does not hide the InstantSince trait's since
Found: `use std::time` + `fn main() throws { let span = 5.millis(); println(f"{span}") }` passes the checker and fails in rustc: NK1343 Internal compiler error, Rustc output `Duration` doesn't implement `std::fmt::Display`; it should be refused at check (no Display for time::Duration) or print the span; cause unknown, suspected the f-string interpolation check in the checker
Needs: none
Changelog: WebAssembly: a library reads the clock. time::now, elapsed, since and Instant arithmetic work in a wasm32-unknown library through the host imports env.nikaia_monotonic (performance.now()) and env.nikaia_wall (Date.now()), which the generated .js supplies; a module that reads no clock imports neither.
Issue: wrong I5: the probe's expected 499500 is wrong, Nikaia's `0..1000` is inclusive and the sum is 500500 (native run)
Owner: none
Comment: none
Friction: pre-push expectations step red on two move-check tests (let_moved_read_again, a_moving_field_taken_out_of_a_parameter_still_keeps_it) that fail on HEAD's own binary too
Disk freed: host-clock/target removed; cache 611M, / 38G free of 252G, no new entries over 100 MB
Reviewed: 5fcd6a5cf95309334242c5af49418b7eb549996bb056620d4b6228d9a9b8f375
Pushed: local 3e6dc51a231f963ce5c04cf4f3799bb022041325
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDuaBq79iLDvmojLDGR
Supervisor: 2026-12-20: auto-accepted (Result/Deviation as written)
