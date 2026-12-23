Result: partial
Files: crates/nikaia-std/src/compiler/prover_calls.nika crates/nikaia-std/src/compiler/lowered/prover_calls.rs crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/nikaia.proofs
Commit: The outside prover takes back a block's changes from a trail, not from copied sets
Body: OutsideProof keeps each change to its name sets on a trail (OutsideUndo); a block's end undoes back to its mark (restore keeps the old rule: a list a block left unproved stays unproved), a guarded `if` takes back only what guard_then added (unguard). OutsideSaved and its seven set copies per block, and the operands copy per guarded `if`, are gone.
Part: #3323
Pushed: local dd9082cb8cbf13ed71c294635034eca266af1e93
Tests: check --bounds scripts/gate.nika output byte-identical to base (11cc0773e); test --both-settings --project tests/compiler --filter prove/bound/outside/tether/keep 495 passed; test --std --filter outside, prove green; pre-push green
Gate: green
Deviation: only the OutsideProof copies are replaced; ProverScope (the largest share) is left, as its arm copies are both alive at the join and the rest needs a trail over ~30 fields and ~195 write sites in prover_walk.nika
Found: none
Needs: supervisor decision: ProverScope copies, 1,446 ProverScope::clone calls in `check --bounds scripts/gate.nika` (2026-12-06, after this commit, target/fast): 1,068 at if/match arms (prover_expr_stmt; prover_join reached 534 times, prover_join_arms 162 times, so 324 copies = 22 % are two arm scopes alive at once with names removed by ProverScope::rebind, ADR-037 D3/D7), 744 arm copies (51 %) thrown away unjoined, 378 (26 %) in prover_for/prover_calls_in/prover_a_call/prover_block thrown away; a trail for the thrown-away 78 % needs every one of ~195 scope writes in prover_walk.nika recorded, no decision yet whether that refactor or a shared (copy-on-write) set is wanted
Changelog: The bounds prover no longer copies its outside-data sets at each block: about 25,000 fewer allocations and 0.8 % fewer instructions on `check --bounds scripts/gate.nika`.
Issue: met docs/issues.md; I7 cause partly right: arm scopes do lose names (rebind), and 162 of 534 ifs join both arms, so not every clone is "only added to"
Owner: none
Comment: #3323 Measured 2026-12-06 (callgrind, check --bounds scripts/gate.nika): base 11cc0773e 862,304,157 Ir, clone_subtree<Text,Set|i64|Text> allocations 189,928; after the OutsideProof trail 855,728,482 Ir (target/fast), 164,540 allocations. Left: ProverScope::clone 1,446 calls (8.50M Ir incl.), outside_fills_block/outside_fills 3,696 set copies (1.30M Ir), ProverWhere::inside 2,220 params copies (0.56M Ir).
Friction: none
Disk freed: none; target/nikaia-project-tests 2.7G, / 6.6G free (84 %), no new cache entry over 100 MB
Reviewed: 77b14d99e4912ffb9dc28a4f944d6aa5e4a92b2af4589ceb7dcbcc5a25159014
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Supervisor: 2026-12-06: accepted (Result/Deviation as written; the ProverScope copies are decided under #3329)
