Result: done
Files: crates/nikaia-std/src/compiler/bounds_rules.nika crates/nikaia-std/src/compiler/bounds_walk.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/bounds_rules.rs crates/nikaia-std/src/compiler/lowered/bounds_walk.rs crates/nikaia-std/src/compiler/lowered/logic/lowered.rs crates/nikaia-std/src/compiler/lowered/logic/lowered/sv_simplex.rs crates/nikaia-std/src/compiler/nikaia.proofs packages/logic/nikaia.contracts packages/logic/nikaia.proofs tests/compiler/tests/a_found_length_rule_survives_a_method_holding_more_facts_than_the_cap.nika tests/compiler/tests/a_found_length_rule_survives_a_method_holding_more_facts_than_the_cap.stdout tests/compiler/tests/a_found_length_rule_survives_a_method_holding_more_facts_than_the_cap.bounds
Commit: bounds rules: check the found rules in batches under the fact cap and keep their facts past it (ADR-369 D4)
Body: A checking walk of `rules_holding` gave all of a type's candidates at once (SvSimplex: 1414), so the 256-fact cap (`most_held`, bounding_hold) evicted their facts and every length rule "failed" at the exits and self calls of check/feasible/big_feasible/form_var. Traced: raising `most_held` to 4096 in the lowered file proved 647/692/703. Fix, as the supervisor decided on #2786: `rules_holding_why` checks candidates in batches of `rules_batch()` (half the cap) through the new `rules_round`; a checking walk keeps the facts `rules_give` gives (`rules_hold`, `BoundsWalk.rule_given`), so `bounding_hold` evicts any other fact first; a walk where the cap evicted a given fact anyway (`rule_evicted`, mark -1 among the failed places) has its failed rules checked again in halves down to one alone; only a rule failing without eviction, or alone, is dropped. Normal (non-checking) walks and the 256 cap are unchanged. `--asserts` why-notes keep only the final failures.
Fixes: #2786
Pushed: local b8527c088822b98951d6193aa00990a7bcc4d770
Tests: new tests/compiler/tests/a_found_length_rule_survives_a_method_holding_more_facts_than_the_cap (Pair with a 300-guard method; `p.b[i]` proved) failed on $NIKAIA_OLD (`p.b[i]` checked, 0 of 1 proved) and passes --both-settings; all 229 `.bounds` tests plus every *rule* test (264) green; packages/logic tests 55 green; `check --bounds packages/logic/src/main.nika`: sv_simplex 150 -> 191 indexes proved, 647/692/703 proved, every other file's summary unchanged; ledgers.nika --check current; lower-std fixpoint stable; clippy, fmt, pre-push green. Cost, wall (4 cores): `check --bounds packages/logic` 28 s -> 99 s (batch of a quarter cap: 127 s, one batch halved on eviction: 129 s and 192 proved); lower-std re-proving std 98 s (old walk) -> 271-289 s. Callgrind Ir, `check --bounds packages/logic/src/main.nika`, 2026-12-05: 327,483,966,315 at 58377be92 ($NIKAIA_OLD) -> 659,685,563,431 at b8527c08 (+101 %, a large increase: more rules survive round 0, so later rounds walk the bodies with many more rules).
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: bounds: a type's found rules are checked in batches that fit the 256-fact cap, their facts kept past it, so a rule is no longer dropped because its fact was evicted (sv_simplex 150 -> 191 indexes proved).
Issue: complete
Friction: none
Disk freed: scratch binaries and callgrind files; target/nikaia-project-tests 678M, / 43G free, no new cache entry over 100 MB
Reviewed: 5cbf22d8ff6ae630d06d7823a45b9c4c6926d06865e0014585229fa32403f329
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwk9ubq9teP7QCErff
