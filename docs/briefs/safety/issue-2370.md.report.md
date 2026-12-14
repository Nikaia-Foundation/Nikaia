Result: done
Files: crates/nikaia-std/src/compiler/prover_scope.nika crates/nikaia-std/src/compiler/prover_walk.nika crates/nikaia-std/src/compiler/lowered/prover_scope.rs crates/nikaia-std/src/compiler/lowered/prover_walk.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/a_guarded_join_carries_its_proof_to_a_binding.nika tests/compiler/tests/a_guarded_join_carries_its_proof_to_a_binding.stdout tests/compiler/tests/a_guarded_join_carries_its_proof_to_a_binding.stderr
Commit: ADR-raw-sinks-1 D14: a binding of a guarded name joined after a clean part carries the guard's proof to the sink; ADR-raw-sinks-1 D14: a guarded name leading a joined path under fs::Root::Anywhere stays NK1308
Body: Reproduced on HEAD 2cc329374: the issue's probe gave NK1308 at `fs::exists(kept.clone(), fs::Root::Anywhere)`. The cause the issue suspected is right: raw_sink_guarded (prover_walk.nika) proves only a part that is the guarded name itself, and prover_let taints `kept` with no proof. Commit 1: new `ProverScope.joined` (dropped on rebind) holds a non-mut `let` whose value is a joined text with a clean lead and only guarded outside parts (raw_sink_proved_join, asked before the rebind). raw_sink_joined, raw_sink_clean_lead and raw_sink_passes("path") accept such a name, and raw_sink_name reads through `.clone()`, so `f"/r/{k.clone()}/x"` passes too, which was also NK1308 before. The probe is now clean. `let e = f"{k}/x"`, an unguarded `let`, and `html::Raw(kept)` stay NK1308. Commit 2, a second defect in the same area: the fs branch admitted a guarded name that leads the text (`fs::exists(f"{k}/x", fs::Root::Anywhere)`, `k + "/x"`) because it tested raw_sink_joined, not the clean lead. D14 asks for "a literal or another clean part before it", which is what the program sink already asks. It now tests raw_sink_clean_lead.
Fixes: #2370
Pushed: local 3030e4f66, 8f0bd8ea7
Tests: a_guarded_join_carries_its_proof_to_a_binding is new, run under both settings and green; it FAILED on the before binaries ($S/old for commit 1, the commit-1 binary for commit 2). Every tests/compiler program that names NK1308, is_component or is_below is green except three: a_manifest_allows_untrusted_paths_per_operation_and_source, migrate_views3_writes_keep_from_the_ledger and nikaia_test_warms_the_program_std. All three fail the same way on the before binary (identical output for the first), so they are red on develop. lower-std reaches a fixpoint after both commits; clippy is clean; pre-push is green.
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A binding of a guarded name joined after a clean part (`let kept = f"/r/{key}/x"` after `path::is_component(key)`) carries the proof to a path sink under `fs::Root::Anywhere` and to the program of `process::run` (ADR-raw-sinks-1 D14). A name that leads the text (`f"{key}/x"`) is NK1308 under `Anywhere`.
Issue: complete
Owner: none
Comment: #2364 #2370 is fixed locally (3030e4f66): `let kept = f"{repo}/target/solver-rod/{key}/solver_rod"` after the `path::is_component(key)` guard now carries the proof to the sink. solver.nika's `return kept` still needs the function-return proof of #2375.
Friction: none
Disk freed: none; target/nikaia-project-tests 1.6G; / 8.2G free of 252G; no cache entry over 100 MB new in this run
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
