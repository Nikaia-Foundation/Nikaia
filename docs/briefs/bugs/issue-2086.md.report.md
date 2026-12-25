Result: done
Files: packages/logic/src/sv_elim.nika packages/logic/nikaia.contracts packages/logic/nikaia.derived packages/logic/nikaia.proofs tests/compiler/tests/solver_regress.nika tests/compiler/tests/solver_regress.stdout tests/solver/regress/20220307-SMPT-RwMutex-PT-r0100w0010-RF-00.smt2 tests/solver/regress/20220307-SMPT-SharedMemory-PT-000020-RF-00.smt2
Commit: solver: a reduction step of the equality elimination sums each pair of columns over the rows of one column, not every row for each pair (SharedMemory-PT-000020-RF-00 past 60 s to 2.4 s); the regress set pins it and the issue's probe
Body: The probe RwMutex-PT-r0100w0010-RF-00 already passes on develop (0.86 s, refuted 2208); dd6a788ff (a Farkas lemma walks its sources' steps) and 5a15299ba (the elimination reads sources in place) fixed it under #2012, and the regress set now pins it. Also fixed: `sv_reduce_step` walked every held row through `sv_dots` for each of the n² column pairs (86 % of SharedMemory-20-RF's time). It now gathers each column's rows and N_v·N_v once, then sums each u's products over the rows of u only. The order and overflow rules of the old `sv_dots` are kept, so answers are the same. Callgrind on SharedMemory-PT-000020-RF-00 at new:steps=58000: 10,605,590,742 Ir before, 2,776,355,722 after (−74 %, 2026-11-21, on HEAD 0d9a57d2 rod plus this change). At 10 s, the 15 files of the issue: SharedMemory-000020-RF now proved in 2.4 s. These 4 are still solved: BART-030-RF 5.9 s, BART-040-RF 8.9 s, Referendum-0500-RF 2.2 s (unknown cases), Referendum-1000-RC 4.9 s. The other 10 still time out, BART-040-RC-00 and RC-14 among them at about 9.5 s either way, which is timing noise.
Fixes: #2086
Tests: old rod vs new rod (both opt-level 3) over 402 files (371 SMPT, tests/solver regress, qflia, sample) at 10 s: no answer differs except SharedMemory-000020-RF (TIMEOUT to proved) and 3 files at the limit (9.4-9.8 s vs 10.02 s); solver_regress blessed with both new files (62 s) and against HEAD's sv_elim.nika it FAILED (timed out after 300 s); nikaia test --project packages/logic 53 passed; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Solver: the equality elimination's reduction step costs Σ row length² + n² per step instead of n² row walks (SharedMemory-PT-000020-RF-00 from past 60 s to 2.4 s, 74 % fewer instructions at 58000 steps); two SMPT files join the regression set
Issue: wrong I7: the traced cause (bounds carrying assumed literals) was already fixed by dd6a788ff under #2012 and the probe passes on 4ee7b48a; the 10 still over 10 s have more causes, and no probe of theirs was given (I5)
Comment: #2086 Still over 10 s after this fix: Referendum-1000-RF, RwMutex-r0010w0500-RC, RwMutex-r0010w1000-RF, RwMutex-r0500w0010-RC/-RF, SharedMemory-000050-RC/-RF, BART-040-RC-00/-14 (about 9.5 s on develop); not yet traced, each needs its own callgrind
Friction: target/fast/nikaia predated HEAD (used target/bins/4ee7b48a4638/nikaia); a scratch rod built from packages/logic/rod/nikaia.toml has no opt-level 3 (that comes from scripts/solver.nika's solver_manifest), so the first 402-file comparison ran an opt-level 0 binary and showed 31 false timeouts
Disk freed: target/smtlib 453 MB and the scratch rods removed; target/nikaia-project-tests 560M; / 18G free of 252G; no new cache entry over 100 MB
Reviewed: 6063565e4510abf995650d1b163ae7d0d1ef5ff3eee4793b62181e70903c5b5f
Pushed: local 01ecefe6ee60f0fb5a8da90098caf27881f67ff6
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
