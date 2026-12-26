Result: done
Files: crates/nikaia-compiler/src/bounds_proven.nika crates/nikaia-compiler/src/lowered/bounds_proven.rs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/prove_run.rs crates/nikaia-compiler/src/lowered/prover_walk.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia-compiler/src/prove_run.nika crates/nikaia-compiler/src/prover_walk.nika tests/compiler/tests/known/an_index_after_a_call_that_grew_the_list_in_the_same_expression.nika tests/compiler/tests/known/an_index_after_a_call_that_grew_the_list_in_the_same_expression.stdout tests/compiler/tests/a_read_before_the_call_that_grows_the_list_is_still_refused.nika tests/compiler/tests/a_read_before_the_call_that_grows_the_list_is_still_refused.stderr tests/compiler/tests/an_index_after_a_call_that_grew_the_list_in_the_same_expression.nika tests/compiler/tests/an_index_after_a_call_that_grew_the_list_in_the_same_expression.stdout
Commit: The prover does not refute an index read whose list a part before it in the same expression may have changed
Body: prover_walk.nika asks every unwritten check of a statement against the facts at the statement's start; a new pre-pass in prover_expr (prover_reshaped_reads) walks the expression's parts in the order they run and marks each index read of a list that an earlier part may change the length of (changes_length_in_expr), and prover_unwritten_check skips those reads. Only lists both indexed and changed in the expression are walked, so other statements cost one collection walk. A read before the change (kept[1] + fill(kept), xs.push(xs[5])) is still refused, pinned by a new .stderr test. WALK_VERSION raised 7.1 -> 8.0 (a kept walk may hold a refusal that no longer holds). The test moved out of known/ (step 1 committed it there as a known defect) and gained the f-string and call-argument forms.
Fixes: #4156
Pushed: local ba8e491c5bef18bfc05e50d643bb41837d758898
Tests: an_index_after_a_call_that_grew_the_list_in_the_same_expression ok, FAILED on $NIKAIA_OLD (NK1207 on kept[1], more[1], given[0]); a_read_before_the_call_that_grows_the_list_is_still_refused ok; nikaia test --known 1 now passes, 6 still fail as before; pre-push green incl. expectations (965 tests), area-tests bounds_/prover_, walk-version; clippy -D warnings clean; lower-std fixpoint clean
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: An index read after a call that grew its list in the same expression is no longer refused: `let s = fill(kept) + kept[1]` and `f"{fill(kept)} {kept[1]}"` build and run, since operands run left to right; a read before the call is still checked against the length it has then.
Issue: wrong I7: the refusal is the prover's refutation walk (prover_walk.nika, prover_unwritten_check asks a statement's checks against the facts at its start; prover_follow_lengths forgets a list's length only after the statement), not bounds_*.nika, whose bounding_expr already forgets a handed list in order at the call
Owner: none
Comment: none
Friction: none
Disk freed: none (target/nikaia-project-tests 579M, disk 42G free, no new cache entry over 100 MB)
Reviewed: 57e044064ccfb2df8d8cbb97a95c5562b739c396e859e3ece81aed0578d08871
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfkyvaANYaLDjyWFkZ
