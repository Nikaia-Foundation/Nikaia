Result: done
Files: docs/solver-research.md packages/logic/nikaia.contracts packages/logic/nikaia.derived packages/logic/nikaia.lock packages/logic/nikaia.proofs packages/logic/src/sv_ask.nika packages/logic/src/sv_check.nika packages/logic/src/sv_dimacs.nika packages/logic/src/sv_proof.nika packages/logic/src/sv_rod_line.nika packages/logic/src/sv_sat.nika packages/logic/src/sv_trim.nika packages/logic/src/sv_xor.nika packages/logic/src/sv_bva.nika packages/logic/tests/a_fresh_atom_defined_by_bva_is_checked.nika packages/logic/tests/a_fresh_atom_defined_by_bva_is_checked.stdout
Commit: logic: bounded variable addition shrinks the formula with a fresh atom, proved by Define steps (bva=N)
Body: SvStep::Define (D<atom>/<clauses>/<hints>) checked by sv_check under ADR-solver-proof-rules-v1 D2: the atom is the next one, each clause names it once, and each resolvent on it is a tautology or held by its hint (hinted RAT, no search); sv_bva.nika runs SimpleBVA within a work budget, logging Define plus Delete for the replaced clauses; rod setting bva=N; stats counters defined/replaced/added; research §7.4.
Fixes: #4447
Tests: nikaia test --filter a_fresh_atom_defined_by_bva_is_checked (new: valid Define accepted with a refutation; used atom, a hint that does not hold its resolvent, a hint that is no entry each rejected with its reason; 4x5 product: 20 clauses replaced by 9, unsat, proof accepted); before the change the log letter D is unparsed (malformed (log)) and bva= is no setting; whole logic package 130 passed; pre-push green; sample: multiplier-verification/03e852aa unsat with 160 Define steps, proof accepted, 0 wrong in both runs
Gate: green
Deviation: item 2 not built: the package has no DRAT, LRAT or Alethe exporter of SvStep (only sv_lemma_alethe for lemmas), so there is nothing to write Define into; item 3's option is the xor engine's rod setting bva=N (like sym=N of #4448), not SvParams, which only the SMT strategy path reads
Found: none
Needs: none
Changelog: Bounded variable addition with proof: the SAT solver's xor engine setting bva=N replaces products of clauses by a fresh atom before the search and logs it as a Define step, which sv_check checks by freshness and RAT; off by default, since on the SAT Competition sample it solves 11 files instead of 13.
Issue: wrong I3: item 2 assumes DRAT/LRAT/Alethe exporters of SvStep, which do not exist in packages/logic; wrong I3: item 3 names SvParams, but the DIMACS/xor path the sample runs reads rod settings, not SvParams
Owner: none
Friction: none
Reviewed: 4498b0a5f72a3e6d367c38fb62c836ed38755d76fea0a0814598761240bf7faa
Comment: none
Pushed: local 68cfc425c97bde5886e884efbf70366a871bf674
Disk freed: none (target/nikaia-project-tests 569M, / 33G free; no new cache entry over 100 MB)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfDULz92b3pCHuS9ox
Supervisor: 2026-12-21: auto-accepted (Result/Deviation as written)
