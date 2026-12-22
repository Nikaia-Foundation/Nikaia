Result: done
Files: crates/nikaia-std/src/compiler/bounds_walk.nika crates/nikaia-std/src/compiler/bounds_rules.nika crates/nikaia-std/src/compiler/lowered/bounds_walk.rs crates/nikaia-std/src/compiler/lowered/bounds_rules.rs crates/nikaia-std/src/compiler/lowered/views.rs crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/nikaia.proofs crates/nikaia-std/src/runtime/nikaia.proofs tests/compiler/tests/a_fact_held_again_takes_one_place_of_a_question.nika tests/compiler/tests/a_fact_held_again_takes_one_place_of_a_question.bounds tests/compiler/tests/a_fact_held_again_takes_one_place_of_a_question.stdout packages/logic/nikaia.contracts packages/logic/nikaia.proofs packages/json/nikaia.proofs packages/db/nikaia.proofs
Commit: Bounds: a fact held again takes one place, a fact of the goal's names is nearest, every batch is given the index rules
Body: Three causes, all needed for sv_sat 809/951. (1) bounding_hold pushed a fact equal node for node to one held (each `index` rule re-says `x >= 0` of an element read), so copies took the 48 places of a question (ADR-prover-walk-v1 D7); a fact held again now moves to the newest place, the `kept` one staying. (2) bounding_nearest: a fact reading only the goal's names is at distance 0, ahead of the free length equations (#3161) that crowded `top >= 0` / `top < len` out. (3) rules_holding_why: a batch of candidates (#2786) is now given every held `index`/`inner` rule too (they stand in `rule_facts`, beside the cap); only failures of the batch's own rules count, and only their `why.broken` notes are kept. `result heap_pop value` was in another batch than `index heap value`, so `top = self.heap[0]` had no bound at `return top`. nikaia.proofs re-keyed by lower-std (questions' fact sets changed); lowered/views.rs: one `position += 1` now proved; packages/logic/nikaia.contracts: `SvSat::heap_pop` and `pick` no longer panic; package proofs re-keyed.
Fixes: #3259
Tests: new test a_fact_held_again_takes_one_place_of_a_question (both settings) green; on the unfixed binary ($NIKAIA_OLD) its lines 70 and 121 are checked (the issue's 809 and 951). tests/compiler run once: 2917 passed, the one failure was this test while I reformatted it mid-run, then green alone. sv_sat probe: 809 and 951 proved, sv_sat 93/159 indexes (was 92), 82/132 operations, every other logic file's totals unchanged. pre-push green, cargo fmt done, clippy clean.
Gate: green
Deviation: the new test covers causes (1) and (2) only; cause (3) needs more than 128 candidates in one type (rules_batch), so sv_sat itself is its probe (`nikaia check --bounds packages/logic/src/sv_sat.nika`, 809 proved)
Found: none
Needs: none
Changelog: Bounds: `heap_pop()`'s result is a position of `value` again in sv_sat (809), and `heap_down`'s derived precondition keeps `start < self.place.len()` (951): a fact held twice takes one place of a question, the goal's own bounds are asked first, and each batch of rule candidates is given the `index` rules of the others.
Issue: wrong I7: the cause is not a circular weakening in rules_holding_why: duplicate facts (equal node for node) filled the 48 places of a question, the free length equations crowded the goal's bounds out, and the batches of #2786 checked `result heap_pop X` without the `index heap X` rules of another batch
Owner: none
Comment: none
Friction: the batches of #2786 hide which given rules a rule check had; no trace shows a rule check's facts, so finding cause (3) took a debug build with eprintln in rules_exit/rules_position (two cycles of about 10 minutes)
Disk freed: none (6.3G free, cache 3.1G; new entries over 100 MB: rust-library-splice/04200b4b 829 MB, rust-library-user/04200b4b 893 MB)
Reviewed: e9af1ce8c3acac784cf94cc8f8b74e37d6dedea08e78aab8657b7ad49842a56f
Pushed: local 73e19c879b8485fce8551765f7f5a4ad18688b88
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-12-06: auto-accepted (Result/Deviation as written)
