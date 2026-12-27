Result: done
Files: crates/nikaia-compiler/src/prover_calls.nika crates/nikaia-compiler/src/prover_walk.nika crates/nikaia-compiler/src/prove_run.nika crates/nikaia-compiler/src/bounds_proven.nika crates/nikaia-compiler/src/lowered/prover_calls.rs crates/nikaia-compiler/src/lowered/prover_walk.rs crates/nikaia-compiler/src/lowered/prove_run.rs crates/nikaia-compiler/src/lowered/bounds_proven.rs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_function_handing_back_the_empty_text_proves_no_start.nika tests/compiler/tests/a_function_handing_back_the_empty_text_proves_no_start.stdout tests/compiler/tests/a_function_handing_back_the_empty_text_proves_no_start.stderr
Commit: Raw-sink prover: a call of a function that may hand back the empty text proves no start (ADR-raw-sinks-1 D18)
Body: Reproduced on develop 9db72707a: `lead() + (cli::args().nth(1) ?? "")` at `process::run` with `fn lead() -> String { return "" }` checked silently, while the inline `"" + ...` warned NK1308 (D18 item 1: the start is the outside argument). Cause traced: `raw_sink_may_be_empty` (prover_walk.nika) and `OutsideProof::starts_nothing` (prover_calls.nika) knew only the `""` literal and names bound to it, not calls; `prover_start` rightly gives `""` start -1, but nothing told the caller the call may be empty. Fix: `ProverOutside::empties`, the functions one value of which may be the empty text (`OutsideProof::ends_empty`: `""`, an empty-bound name, such a call, a branch of an if/match/block, a join of two such), settled in `prove_outside`'s rounds; both checks treat a call of one as starting nothing. WALK_VERSION 4.0 -> 5.0 (a soundness fix: a kept walk may hold a missing warning).
Fixes: #3576
Pushed: local 526dc6f481a02f9be0300c0ddd01cdc395fd33a8
Tests: new a_function_handing_back_the_empty_text_proves_no_start (5 shapes warn NK1308: direct call, let-bound call, a branch handing back "", a wrapper, a function handing back the join; twin `"./"` silent) failed on $NIKAIA_OLD (no warning), passes --both-settings; an_empty_text_or_a_match_binding_proves_no_start green; pre-push green (expectations 941 tests, walk-version, lowered-digest); clippy -p nikaia-compiler clean; lower-std fixpoint stable
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Raw-sink prover: a join led by a call of a function that may hand back the empty text now starts with what follows the call, so text from outside there warns NK1308 (ADR-raw-sinks-1 D18 item 1).
Issue: complete
Owner: none
Comment: none
Friction: `nikaia fmt` (HEAD's binary and target/fast alike) rewrites the whole of prover_calls.nika and prover_walk.nika (continuation lines of `while`/`||` conditions re-indented), so HEAD is not in fmt's style there; I kept my hunks fmt-clean by diffing fmt of HEAD against fmt of mine instead of formatting the file
Disk freed: none (target/nikaia-project-tests 562M, / 47G free, no new entry over 100 MB)
Reviewed: 3351c04f330610a271e7349313f227da5d467cc9b6c0eebade18a9e4ba8a43fd
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
