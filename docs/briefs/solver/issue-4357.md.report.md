Result: done
Files: packages/logic/src/sv_check.nika packages/logic/src/sv_proof.nika packages/logic/tests/a_certificate_with_many_assumptions_is_replayed.nika packages/logic/tests/a_certificate_with_many_assumptions_is_replayed.stdout packages/logic/nikaia.contracts packages/logic/nikaia.derived packages/logic/nikaia.lock packages/logic/nikaia.proofs
Commit: logic: the certificate replay tests each assumed literal against the lemma's clause during the walk, with no list sorted
Body: Profile on SMPT RwMutex-PT-r0010w1000-RF-00 at ba95fdba1 (callgrind 2026-12-20, `solver_rod new:cases=1099511627776`, proved l15103f4120): total 8.35 G (not 18.3 G: the Fourier-Motzkin commit of #4356 had already cut it), SvReplay::step 1.86 G inclusive, SvAssumes::assumed 2.70 G, made up of 15,103 calls from the replay (1.35 G) and 15,103 from SvBook::farkas (1.35 G), about 89k Ir per call. Of gather's work, its own share was 1.33 G and the u32 drift sort 1.35 G: a lemma here assumes about 2,000 literals (846 on average over 50,954 walks), so the cost was per literal (copying memos, then sorting), not the depth of the walk. Fix: the replay calls the new SvAssumes::covers, which marks the clause's literals (`in_clause`, stamped) and tests each assumed literal's negation against them as the walk finds it. It keeps only the ones left out, never sorts, and builds its memos in walk order. The least literal left out is still the one named, so the rejection text is unchanged. `assumed` (search, simplex) still sorts. left_out is gone. Every step is still replayed in full. After: total 7.56 G, SvReplay::step 1.05 G, SvBook::farkas 1.69 G (1.65 G before), same answer and counts.
Fixes: #4357
Pushed: local 2269003a30f67d947bbd8674992e8525c0f5c380
Tests: packages/logic `nikaia test` with the pin: 124 passed. The new test a_certificate_with_many_assumptions_is_replayed (a 200-link chain proved and replayed, plus a lemma that leaves out a negation and is still rejected) prints the same on the old code, as it should for a cost change, so no fails-before. `solver.nika run --summary --timeout 10 target/smtlib/qflia`: 581 files, wrong 0, all 177 certificates checked. pre-push green with every file staged (area-tests solver_ prover_ green).
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: The certificate replay checks lemmas without sorting what they assume | The proof checker tests each literal a Farkas lemma assumes against the lemma's clause as its walk finds it, instead of building and sorting the list; on SMPT RwMutex-PT-r0010w1000-RF-00 the replay falls from 1.86 G to 1.05 G instructions and the file from 8.35 G to 7.56 G.
Issue: wrong I5: the 10.8 G of 18.3 G figure was stale at the lane's HEAD (SvReplay::step 1.86 G of 8.35 G before this change, so Done when's 3 G already held); wrong I7: the cost was not the walk or repeated checks but per-literal copying and sorting of about 2,000 literal assumption sets
Friction: none
Disk freed: five intermediate solver-rod builds deleted (target/solver-rod now 479M); target/nikaia-project-tests 569M, no new entry over 100 MB; / has 37G free
Reviewed: 14a3a0f177ab3ac5fc83e3eb2032fabb0d28cc54793c88fb28ade021eeba6526
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfDULz92b3pCHuS9ox
