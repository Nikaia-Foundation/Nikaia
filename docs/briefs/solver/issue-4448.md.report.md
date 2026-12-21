Result: done
Files: packages/logic/src/sv_sym.nika packages/logic/src/sv_check.nika packages/logic/src/sv_proof.nika packages/logic/src/sv_ask.nika packages/logic/src/sv_trim.nika packages/logic/src/sv_xor.nika packages/logic/src/sv_dimacs.nika packages/logic/src/sv_rod_line.nika packages/logic/src/sv_sat.nika packages/logic/tests/symmetric_copies_are_searched_once.nika packages/logic/tests/symmetric_copies_are_searched_once.stdout packages/logic/nikaia.contracts packages/logic/nikaia.derived packages/logic/nikaia.lock packages/logic/nikaia.proofs packages/logic/nikaia.proofs.d/40efbaa9a30e4e9df8c99e34f34c4d6ec6428c205cb5aeeed672abc8d5f83ed3 packages/logic/nikaia.proofs.d/4bb5246c06c1c6e16dc380a621a6e5a0e384903f22e65f67630b24448eb8fccf packages/logic/nikaia.proofs.d/6403ebdbaad3972e5a3750e5abf18d7c0090bb2e90ecb50b60a5225ba26801c1 packages/logic/nikaia.proofs.d/a87cf3f4b86aefd89dffcaad449abf4c218a0bcd37525c4e7ea469fc29150085 scripts/solver.nika docs/solver-research.md
Commit: logic: symmetric copies are searched once, symmetry breaking proved by Substitute steps (sym=N)
Body: SvStep::Substitute (u<lits>/<witness>) checked by sv_check under ADR-solver-proof-rules-v1 D3; sv_sym.nika finds generators by colour refinement within a budget and adds exclusive units and lex-leader binaries, each a Substitute step; rod setting sym=N; compare --sat --settings S; research §7.3.
Fixes: #4448
Pushed: local ef9d07d57a89cb505766bb0c5d90a8d3b9db10ee
Tests: packages/logic nikaia test 129 passed (new symmetric_copies_are_searched_once: valid swap accepted, 3 bad witnesses rejected with reason, PHP 5/10/12 unsat with accepted proofs); PHP 12-into-11 338 ms sym on vs >60 s off; pre-push green; sv_check.nika 1155 lines
Gate: green
Deviation: the switch is the rod setting sym=N in the xor engine line (sv_xor_line, sv_sat_xor_sym), not an SvParams field; scripts/solver.nika compare --sat gained --settings S to measure it
Found: none
Needs: none
Changelog: Symmetry breaking with proof: the SAT solver's xor engine setting sym=N finds symmetries of the clauses and breaks them with clauses the proof log justifies by Substitute steps, which sv_check checks; pigeonhole 12 into 11 is refuted in 0.3 s instead of timing out.
Issue: meets docs/issues.md
Owner: none
Comment: none
Friction: the first #4071 sample run was killed with the session and was rerun (about 45 min); the sample has one symmetric solved file, so sym=N stays off by default (13 vs 14 solved, PAR-2 109.0 vs 108.2 s, 0 wrong)
Disk freed: 8 MB (scratch pigeonhole files and package copy); target/nikaia-project-tests 569M, / 36G free; no new cache entry over 100 MB
Reviewed: 4710e000987379e31626941a1e392b517913aefd0d6545af705bf19e7b4b1aa5
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfDULz92b3pCHuS9ox
Supervisor: 2026-12-21: auto-accepted (Result/Deviation as written)
