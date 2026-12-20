Result: done
Files: crates/nikaia-std/src/compiler/bounds_derived.nika crates/nikaia-std/src/compiler/bounds_walk.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/bounds_derived.rs crates/nikaia-std/src/compiler/lowered/bounds_walk.rs crates/nikaia-std/src/compiler/lowered/check_texts.rs crates/nikaia-std/src/compiler/lowered/logic/lowered.rs crates/nikaia-std/src/compiler/lowered/logic/lowered/logic_lia.rs crates/nikaia-std/src/compiler/lowered/logic/lowered/sv_simplex.rs crates/nikaia-std/src/compiler/nikaia.proofs crates/nikaia-std/src/runtime/nikaia.proofs benches/lowering/nikaia.proofs packages/logic/nikaia.proofs packages/yaml/nikaia.proofs tests/compiler/tests/prove_element_bound_one_caller_over.bounds tests/compiler/tests/prove_element_bound_parameter.bounds tests/compiler/tests/prove_element_bound_popped.bounds tests/compiler/tests/two_lists_every_caller_hands_equally_long_bound_each_other.nika tests/compiler/tests/two_lists_every_caller_hands_equally_long_bound_each_other.stdout tests/compiler/tests/two_lists_every_caller_hands_equally_long_bound_each_other.bounds
Commit: Two lists every caller hands equally long are found so at the callee's entry
Body: ADR-prover-found-facts-v1 D11 as decided on #3366: `derived_claims` (bounds_derived.nika) now proposes `a.len() <= b.len()` for two list parameters where the body compares a position with `a.len()` and indexes `b` (at most 4 per function, after the widened shapes); a new `DerivedClaim.measured` flag marks a left side that is a list's length, stated at the entry and asked at each call in bounds_walk.nika. Probe `fn clear(present: ref Vec[bool], mut ups: Vec[i64]) { ... ups[k] = 0 ... }` called after pushing both lists in one loop: before `ups[k] checked: the length of another list ... (#388)`, now `proved` with `derived clear: present.len() <= ups.len()`. It also proves the issue's sampled site in logic_lia.nika (ups/downs/present/tried reads) and sites in check_texts.nika and sv_simplex.nika; three prove_element_bound_* expectations gain the true claim row; four committed ledgers refreshed for the new questions.
Fixes: #3366
Tests: new tests/compiler/tests/two_lists_every_caller_hands_equally_long_bound_each_other (--both-settings green; failed on $NIKAIA_OLD: `ups[k] checked` instead of `proved`); check --bounds of all 131 .bounds tests old vs new: only the 3 blessed prove_element_bound_* rows and the new test differ; lower-std fixpoint stable; clippy green; ledgers --check green after refresh; packages/logic tests 60 of 61, the GCD-test test in sv_simplex.nika:4055 overflows its stack on $NIKAIA_OLD too (red on develop)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Two list parameters every caller hands equally long are found so at a private function's entry (ADR-prover-found-facts-v1 D11): `ups[k]` under `k < present.len()` needs no check.
Issue: complete
Friction: none
Disk freed: none (target/nikaia-project-tests 1.3G, / 30G free, no new cache entry over 100 MB)
Reviewed: 19227ff4658ebd2ad3015d0d814a2fb89e198dc444b66aec217fb88f530ea08e
Pushed: local d15ff96a50e192aedb146209dd013139f8daaabd
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwk9ubq9teP7QCErff
