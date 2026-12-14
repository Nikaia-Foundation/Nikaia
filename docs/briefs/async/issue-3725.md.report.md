Result: done
Files: crates/nikaia-std/std.contracts crates/nikaia-std/src/io.rs crates/nikaia-std/src/compiler/emit_stmt.nika crates/nikaia-std/src/compiler/emit_core_args.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/emit_core_args.rs crates/nikaia-std/src/compiler/lowered/emit_stmt.rs tests/compiler/tests/a_walk_of_standard_input_resumes_after_a_step_times_out.nika tests/compiler/tests/a_walk_of_standard_input_resumes_after_a_step_times_out.stdout
Commit: Walks of standard input take within: per step, and a TimedOut step resumes
Body: io::lines/byte_lines/bytes(within: d) are new (within) entries found by their form (ADR-external-waits-v1 D1, D2): step_throws io::IoError and task::TimedOut, TimedOut in resumes. io.rs: Lines<K, E = IoError> and ByteLines<E = IoError> carry an optional per-step deadline; StepFails::TIMED gates the wait at compile time; lines_within, byte_lines_within, bytes_within/TimedBytes (Rust error net::ReadFailed). emit_stmt: a loop catch over a timed walk opens ReadFailed as the function's sum or the box, as an expression catch does. emit_core_args: the comma before the options counts a within: deadline, so io::lines(within: d) no longer lowers to lines_within(d true). Rust added (#557 / #125, ADR-platform-layer-v1: the wait is a platform primitive, D4): io.rs StepFails, ready_by, deadline_of, lines_within, byte_lines_within, bytes_within, TimedBytes.
Fixes: #3725
Tests: new a_walk_of_standard_input_resumes_after_a_step_times_out --both-settings ok (failed on the unfixed compiler: NK1109 `io::bytes` has no option called `within`, NK1103); io_standard_input_arrives_in_pieces, a_within_form_is_found_for_any_contract_entry ok, --filter within 30 ok; clippy, cargo fmt, lower-std fixpoint, pre-push green; callgrind io::lines() walk of 20000 lines without within:, opt-level 3, blocking: 3,933,261 Ir at d2fe068c4 -> 3,941,730 (+0.22 %), 2026-12-14
Gate: green
Deviation: within: is three (within) entries found by form, not an option `within: Duration? = null` on the plain walks: listing TimedOut in the plain walks' step_throws would change every io::lines program's error set and catch exhaustiveness (D3); the call written is the same.
Deviation: io::bytes(within:) is Rust (TimedBytes in io.rs), not Nikaia beside ByteStream: a Nikaia TimedByteStream lowers its step error to the file's sum __NikaiaThrows_io_IoError__task_TimedOut, which error::holds does not see through, so a loop catch arm task::TimedOut could never match it.
Found:
Needs:
Changelog: Walks of standard input with a deadline per step: `io::lines(within: d)`, `io::byte_lines(within: d)` and `io::bytes(within: d)` throw `task::TimedOut` from a step that waits longer than `d`; a `catch` at the loop's end takes it and the walk reads on, nothing of the input lost (ADR-external-waits-v1 D1, D2).
Issue: ok
Friction: `nikaia fmt` (target/fast, this branch) re-indents if/else arms under a multi-line condition in emit_core_args.nika and emit_stmt.nika as committed on develop (about 190 lines each), while pre-push's fmt passes them; reverted to the committed text by hand; a project build links the working-tree std, so the before figure needed NIKAIA_SYSROOT on a HEAD copy
Disk freed: none; target/nikaia-project-tests 747M, / 40G free of 252G
Reviewed: dd807b85fa000421697e659ec66726a84b2d67957ca53247ef56c5d3326ae91a
Pushed: local a3ef9bcead528bf71e197ff1ba4acb1636acd5b6
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDv58s4ABZjDMtxcbrQ
Supervisor: 2026-12-14: accepted; deviation 1 is D3, deviation 2 (TimedBytes in Rust) filed as #3828.
