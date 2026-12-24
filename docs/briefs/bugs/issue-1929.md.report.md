Result: done
Files: crates/nikaia-std/src/compiler/bounds_walk.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/bounds_walk.rs crates/nikaia-std/src/compiler/lowered/logic/lowered.rs crates/nikaia-std/src/compiler/lowered/logic/lowered/logic_lia.rs crates/nikaia-std/src/compiler/lowered/logic/lowered/sv_simplex.rs crates/nikaia-std/src/compiler/lowered/sharing.rs crates/nikaia-std/src/compiler/nikaia.proofs tests/compiler/tests/a_list_a_callee_only_grows_keeps_its_index_across_the_call.nika tests/compiler/tests/a_list_a_callee_only_grows_keeps_its_index_across_the_call.stdout tests/compiler/tests/a_list_a_callee_only_grows_keeps_its_index_across_the_call.bounds tests/compiler/tests/prove_call_keeps_untouched_fields.nika tests/compiler/tests/prove_call_keeps_untouched_fields.bounds
Commit: A list a callee only grows keeps its index facts across the call (ADR-prover-found-facts-v1 D16)
Body: bounding_by_frame renames each length of the call's frame that is in `lengths` but not in `falls`, `values` or a changed `parts` (new frame_only_grows) to a fresh name before forgetting the frame, then adds `len >= old`; works for `mut self` and `mut` parameters, nested callees through the frame fixpoint. Newly proved in std: sv_simplex `self.var_col[v]` after `cut_check` (the issue's 883/884, now line 2150), sharing `join`'s `self.parent[one] = other`, logic_lia `lg_indexed`'s `at += 1`.
Fixes: #1929
Tests: new test a_list_a_callee_only_grows_keeps_its_index_across_the_call green with --both-settings (lines 45, 54, 95 proved; the pop variants 63, 101 stay checked), and it failed on the unfixed binary target/bins/d39798fe98c1 (45, 54, 95 checked); check --bounds over all 225 .bounds tests old vs new: only prove_call_keeps_untouched_fields changed (line 71 `self.rows[r]` now proved, re-blessed); it prove:: filter and ledgers --check run; lower-std fixpoint holds
Gate: green
Deviation: D16 is derived from the callee's frame (a length in `lengths` and not in `falls` only grows), not proved by the solver at each return, so only `len >= old` is found, never `len == old + 1`
Found: none
Needs: none
Changelog: Prover: a list a callee only grows (push, extend through another method) keeps its index facts across the call, for `mut self` and `mut` parameters (ADR-prover-found-facts-v1 D16).
Issue: meets docs/issues.md; the cited sv_simplex lines 883/884 have since moved to line 2150
Friction: none
Disk freed: none (cache 2.9G, 9.9G free on /, no new entry over 100 MB)
Reviewed: 176173bdcf0555aeec70a6f8a7e12dc78c8744eadb0a8ecf1d80771590c6996e
Pushed: local 1520a450959c5288d37a74cb14a730454b717e10
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-12-05: auto-accepted (Result/Deviation as written)
