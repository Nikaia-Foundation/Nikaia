Result: done
Files: crates/nikaia-std/src/task.rs crates/nikaia-std/src/task/group.rs crates/nikaia-std/src/compiler/check_core_expr.nika crates/nikaia-std/src/compiler/check_core_stmt.nika crates/nikaia-std/src/compiler/check_facts.nika crates/nikaia-std/src/compiler/emit_core_args.nika crates/nikaia-std/src/compiler/names.nika crates/nikaia-std/src/compiler/throws.nika crates/nikaia-std/src/compiler/nikaia.proofs crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_core_expr.rs crates/nikaia-std/src/compiler/lowered/check_core_stmt.rs crates/nikaia-std/src/compiler/lowered/check_facts.rs crates/nikaia-std/src/compiler/lowered/emit_core_args.rs crates/nikaia-std/src/compiler/lowered/names.rs crates/nikaia-std/src/compiler/lowered/throws.rs tests/compiler/tests/async_read_after_failure_received_is_abandoned.nika tests/compiler/tests/async_read_after_failure_received_is_abandoned.stdout tests/compiler/tests/async_read_after_failure_received_is_abandoned.stderr docs/specification/adr/README.md
Commit: ADR-async-v7 D43: a read of a pending value whose failure a task received throws task::Abandoned
Body: The main line's read of a shared pending value (task::Read) goes through the new Read::here(), which returns Err(task::Abandoned, with received_earlier set and the failure as its cause) and no longer re-raises the failure with resume_unwind. names.nika received_reads finds a bare 'let a = async e' whose first later mention starts a task and that a later statement reads. check_core_task_walked then counts task::Abandoned at that read (NK2605 when nothing receives it), and throws.nika infers it. The emitter writes {handle}.here() for the main line's wait only. The ADR index names D43 as built. Rust added for #557/#125: task.rs (Abandoned.received_earlier, its Display) and task/group.rs (Here, Read::here), the std runtime (async lane exception).
Fixes: #2884
Pushed: local 9f7dc626d7430c1480699873f6a8d8e0c7eabc31
Tests: the new tests/compiler program async_read_after_failure_received_is_abandoned is green --both-settings and FAILED on the unfixed compiler (target/bins/68f9dd7f555a/nikaia). nikaia test --filter async: 199 passed, 0 failed. cargo test -p nikaia-std --lib task:: ran 0 tests (that module has none). clippy, cargo fmt and pre-push are green. lower-std was run to its fixpoint.
Gate: green
Deviation: the test's .stdout has no "b's fallback: bad" line. By ADR-async-v7 D22 step 3, b's fallback runs at b's wait point, and the main line never reaches it once a's read throws Abandoned. The issue's expected .stdout was not taken from a reference run.
Deviation: Abandoned's message says "an earlier mention of it received the failure" and does not name the receiving task, because the Read does not know which mention took it.
Found: none
Needs: none
Changelog: Reading a task's value after an earlier mention received its failure throws task::Abandoned (ADR-async-v7 D43). The read used to re-raise the original failure as a panic. It now throws task::Abandoned, with that failure as its cause, which a catch or the function's throws clause can handle.
Issue: wrong I5: the expected .stdout (with "b's fallback: bad") was not a reference run and contradicts D22. To-build step 1 (NK1343) was already fixed on develop when the run started.
Owner: none
Comment: none
Friction: scripts/probe.nika refuses a probe in the scratchpad, so the probe was run directly with target/fast/nikaia.
Disk freed: none (target/nikaia-project-tests 2.2G, / 7.2G free, no new cache entry over 100 MB)
Reviewed: af7a144ee43ed7d56660b55a427053920fe2bb03084c2b86bd794e040cfcd501
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-12-05: auto-accepted (Result/Deviation as written)
