Result: done
Files: crates/nikaia-std/src/compiler/prover_calls.nika crates/nikaia-std/src/compiler/prover_state.nika crates/nikaia-std/src/compiler/prover_walk.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/prover_calls.rs crates/nikaia-std/src/compiler/lowered/prover_state.rs crates/nikaia-std/src/compiler/lowered/prover_walk.rs tests/compiler/tests/known/a_call_of_code_keeps_the_rule_of_self.nika tests/compiler/tests/known/a_call_of_code_keeps_the_rule_of_self.stdout tests/compiler/tests/a_call_of_code_keeps_the_rule_of_self.nika tests/compiler/tests/a_call_of_code_keeps_the_rule_of_self.stdout tests/compiler/tests/a_call_of_mut_code_drops_the_rule_of_self.nika tests/compiler/tests/a_call_of_mut_code_drops_the_rule_of_self.stderr
Commit: Prover: a call of a code parameter changes what it is handed only where its type takes it mut
Body: prover_changes_here asked prover_mut_param_in of any called name, which answers "may change" for a name that is no free function, so hasher(self.mask) dropped self.mask and the rule of S was not proved at self.keep(h). New ProverState.code_params (prover_code_params, set per body before raw_sink_mut_starts) holds each code parameter's own fn(mut S) flags (Type.is_mut, #1134); prover_arg_may_change consults it first; a name the body binds again (let, for, assign, lambda parameter) is left out. Probe s.nika from #3764: before NK1300 at s.nika:8:3 "nothing before it shows it", now "Checked s.nika" and run prints 3. ADR-prover-walk-v1 D15 (paths a call may change are unknown) and ADR-views-v5 D3 (only a mut parameter changes the caller's value). The issue's generic wrapper hash_with(hasher, self.mask) already checked on develop before the fix
Fixes: #3764
Pushed: local a2595d5f30f8501dcf92088ae37636effbf722cd
Tests: known test a_call_of_code_keeps_the_rule_of_self failed on the unfixed compiler (NK1300 at 9:3), committed alone as a known defect, moved into tests/ by nikaia test --known after the fix; new a_call_of_mut_code_drops_the_rule_of_self.stderr (fn(mut i64) still refused with NK1300, both settings); nikaia test --filter prover/rule/code/mut_param/lend/assert 223 passed 0 failed; lower-std fixpoint stable; cargo check nikaia-std --features compiler clean; pre-push green (expectations 856)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: The prover keeps a type's rule past a call of a code parameter that does not take its argument mut (#3764)
Issue: wrong I5: the issue says the free generic wrapper hash_with(hasher, x) fails the same way, but on develop 78369d2b it already printed Checked; wrong I7: the suspected path writing "a field of root it changes is not followed" is not reached, the cause is prover_mut_param_in in prover_calls.nika answering true for a callee that is no free function, reached through prover_changes_here
Friction: none
Disk freed: none (target/nikaia-project-tests 1.6G, / 34G free, no new cache entry over 100 MB)
Reviewed: 47cdd866192a83f4b9acacdd28ab24ae3094fc08140bfca61eb0e9fed7d1f91e
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR6czTQ6zGvP8DbqM7M
