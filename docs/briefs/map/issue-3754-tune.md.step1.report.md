Result: partial
Files: crates/nikaia-std/src/compiler/prover_walk.nika crates/nikaia-std/src/compiler/lowered/prover_walk.rs crates/nikaia-std/src/compiler/bounds_walk.nika crates/nikaia-std/src/compiler/lowered/bounds_walk.rs crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/nikaia.proofs tests/compiler/tests/a_mask_by_a_term_bounds_the_let_it_names.nika tests/compiler/tests/a_mask_by_a_term_bounds_the_let_it_names.stdout tests/compiler/tests/a_mask_by_a_term_bounds_the_let_it_names.bounds
Commit: A mask by a term bounds the name it is bound to, one side read is enough
Body: The assert prover knew `x & c` only for a constant `c`; `let i = h & mask` of two terms is now within `0..=mask` where `mask` is not below zero (as loops have had since #3682), so `MapTable::fixed`'s precondition is proved at its calls. The bounds walk had the rule for two read sides (#3637) and gave up where one side is a call's result; each side read now bounds the result alone, so `let index = self.insert_index(..) & self.mask` is a bucket. The test failed before the fix: NK1300 on both `need` preconditions (`$NIKAIA_OLD`).
Part: #3754
Tests: a_mask_by_a_term_bounds_the_let_it_names (new; NK1300 on the old binary), a_mask_by_a_value_not_known_stays_refused, a_call_that_returns_a_masked_value_bounds_its_caller, a_loop_that_masks_a_value_keeps_its_interval pass; pre-push expectations green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: The prover bounds `a & m` of two terms where the other side is not read, a call's result too
Issue: complete
Friction: none
Reviewed: ad3f098aff7fd89593b98063980fac804afbd9f333a266df8b514d4f04faf026
Pushed: local 57144ccf4ce8af7333f4e0a1dd64bb3a8c00c851
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR6czTQ6zGvP8DbqM7M
