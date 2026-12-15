Result: done
Files: crates/nikaia-std/src/compiler/check_facts.nika crates/nikaia-std/src/compiler/check_fallible.nika crates/nikaia-std/src/compiler/emit_core_flow.nika crates/nikaia-std/src/compiler/emit_stmt.nika crates/nikaia-std/src/compiler/emit_sums.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_facts.rs crates/nikaia-std/src/compiler/lowered/check_fallible.rs crates/nikaia-std/src/compiler/lowered/emit_stmt.rs crates/nikaia-std/src/compiler/lowered/emit_sums.rs crates/nikaia-std/src/compiler/nikaia.proofs crates/nikaia-std/src/error.rs crates/nikaia-std/src/io.rs crates/nikaia-std/src/net.rs crates/nikaia-std/src/runtime/bytes.nika crates/nikaia-std/src/runtime/lowered.rs crates/nikaia-std/src/runtime/lowered/bytes.rs tests/compiler/tests/a_loop_catch_opens_a_step_that_throws_two_errors.nika tests/compiler/tests/a_loop_catch_opens_a_step_that_throws_two_errors.stdout
Commit: A loop catch opens a step's sum of errors, and io::bytes(within:) is Nikaia
Body: Item 1: a for whose step throws two errors or more (a Seq with fails > 1, also a user Iterator) gets the new CheckFacts.boxed_step_loops; its catch opens the error as the box, as a timed read's does (emit_stmt), so an arm per type matches through error::holds (was NK1343: match over the sum with the variant's pattern, else arm lost). error::holds/opened also see std's own runtime sum __NikaiaThrows_io_IoError__task_TimedOut (sum_probes puts it before the program's registered sums). Item 2: TimedBytes and bytes_within are gone from io.rs; runtime/bytes.nika has TimedByteStream and bytes_within over io::Stream::read(within:), the only platform call (ADR-external-waits-v1 D4). ReadFailed moves from net.rs to io.rs (net re-exports it), so std builds without async-io; read_within is ungated, stdin_ready has an always-ready fallback without a poller, as ready_by has. emit_sums writes From<nikaia_std::io::ReadFailed>, and From<nikaia_std::runtime::__NikaiaThrows_io_IoError__task_TimedOut> for a program sum holding both. Rust changed for #557/#125: io.rs (ReadFailed moved, stdin_ready fallback), error.rs (std sum probe), net.rs (re-export).
Fixes: #3828
Tests: new a_loop_catch_opens_a_step_that_throws_two_errors --both-settings ok (failed on the unfixed compiler with NK1343); a_walk_of_standard_input_resumes_after_a_step_times_out --both-settings ok; --filter loop_catch 8 ok, within 30 ok, timed_out 1 ok; clippy --all-targets and nikaia-std --no-default-features clean; lower-std at fixpoint
Gate: green
Deviation: the new test's user iterator cannot declare resumes (impl Iterator ... resumes(X) is a parse error in user code), so its arms end the loop; the resuming walk is covered by the stdin test over the Nikaia io::bytes(within:)
Changelog: A loop's catch over an iterator whose step throws two errors takes each by its type; io::bytes(within:) is written in Nikaia
Issue: fits docs/issues.md; item 1 named error::holds, the missing part was the emitter not opening the step's sum as the box
Friction: none
Disk freed: none; target/nikaia-project-tests 760M, / 39G free, no new cache entry over 100 MB
Reviewed: 16609cbf09c0ef852f517e380af471edca1bb40c2c07d6b28330ce94677cd331
Pushed: local 4a9b444b7925b3199929fd3024d2a0d526ed88b6
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDv58s4ABZjDMtxcbrQ
Supervisor: 2026-12-14: accepted; the resumes parse error is filed as #3832.
