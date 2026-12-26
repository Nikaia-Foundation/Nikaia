Result: done
Files: crates/nikaia-compiler/src/check_arm_leaves.nika crates/nikaia-compiler/src/check_core_stmt.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_arm_leaves.rs crates/nikaia-compiler/src/lowered/check_core_stmt.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_let_over_arms_of_a_lent_param_and_a_made_value_is_the_view.nika tests/compiler/tests/a_let_over_arms_of_a_lent_param_and_a_made_value_is_the_view.stdout tests/compiler/tests/known/a_let_over_arms_of_a_lent_param_and_a_made_value_is_the_view.nika tests/compiler/tests/known/a_let_over_arms_of_a_lent_param_and_a_made_value_is_the_view.stdout
Commit: checker: a let over a lent view's and a made value's arms lends the made one
Body: New rule views_and_made_arms_bound (check_arm_leaves.nika), called from the non-text let typing in check_core_stmt.nika. It applies when the let is not mut, its binding is not moved out, it binds one name, and its if/match arms are lent views (a lent param, a view binding, a payload bound from a view subject) plus values made there. The made arms go into facts.lent_reads and are emitted as `&made`, which Rust's temporary lifetime extension keeps alive. The binding is typed as the view. Text keeps EitherText (ADR-text-representation-v2 D13). The known defect from 8ba125db moves into tests/.
Fixes: #4427
Tests: issue probes a/b/c/d were NK1343 on HEAD c90be1de3 and now print 5/5/2/5; the new test (enum, match payload, struct literal, call, Vec [], String payload) printed NK1343 on the old binary and now prints 70 in both settings; the edge cases `let mut`, owned local plus made, and value pushed into a kept list give the same output before and after; --both-settings filters arm 99, lent_ 171, choice 13 all pass; lower-std fixpoint unchanged; clippy clean; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A `let` whose `if`/`match` arms mix a lent parameter (or another view) with a value made in an arm no longer draws NK1343: the made value is lent where it stands and the binding is the view (#4427).
Issue: complete; the suspected place lent_arms_bound/choice_of_views_and_text handles only Text, so the fix is a sibling rule for non-text types (close to the suspicion, not wrong I7)
Owner: none
Comment: none
Friction: none
Disk freed: 0; target/nikaia-project-tests 1.7G, / 11G free, no new cache entry over 100 MB
Reviewed: b9faf045cf7a19c05ff4935fbc0df67f9e7d14a9a5bfead62b93cfcf728f21d2
Pushed: local 030976a431673dfb15438d8361f043aa98671d7a
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfkyvaANYaLDjyWFkZ
