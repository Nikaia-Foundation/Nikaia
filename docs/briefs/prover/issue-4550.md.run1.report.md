Result: partial: item 1 done, the cause measured and named. Item 2 (remove the added walks) is left and waits for #4044. Item 3 (lower work.baseline) is left: HEAD gives exactly the raised figures, so no line can be lowered.
Files: none
Commit: none
Body: I measured each commit with a release binary built from a git archive of it. Each run was `nikaia build --locked` of packages/logic and then packages/logic/rod, with a fresh NIKAIA_CACHE_DIR and NIKAIA_WORK_LOG, summed as workgate.nika sums them (2026-12-21). sv_cnf walks/asks: 96d83623f 1728/3370; bccc04a3b (after 70ac34d80) 1580/3024; 2a0b82eff 3100/6077; 590d58b31 3100/6072; aee878077^ 3100/6077; aee878077 3100/6077; HEAD 39f8bfba3 3100/6077. sv_sat at the same points: 2039, 2048, 5201, 5210, 5201, 5201, 5201. The walks of one body are identical before and after (sv_cnf 686/1352 a pass). What grew is the number of passes: each file now has 5 WORK lines (3 in the logic build, 2 in the rod build) where it had 3 (2 and 1). The step lies between bccc04a3b and 2a0b82eff. In that range only d63e6bd93 touches the prover: its settle worklist (panics.rs, bounds_package_settle in package_plan.nika) proves a whole file again each round some caller refutes a derived claim. The two merges in the range change only emit_*/text_tiers. d63e6bd93 alone does not build (its lowered package_plan.rs came later), so the attribution rests on that range.
Fixes: none
Pushed: none
Tests: none run, since nothing was committed. The measurements are in Body.
Gate: green
Deviation: item 2 not built: walking only the bodies whose taken claims a removed candidate changed (ADR-prover-graph-v1 D4, "exactly the programs whose facts carried it") needs per-body reuse across settle rounds, and field rules (rules_settle) and reports make which bodies a removed claim reaches a design question of #4043/#4044.; item 3 not built: there is nothing to lower, since HEAD equals the raised baseline line for line.
Found: none
Needs: #4044
Changelog: none
Issue: wrong I7: aee878077 (cheap tier, D6) adds no walk: aee878077^ already gives sv_cnf 3100/6077 and sv_sat 5201/21761, and aee878077 gives the same. The growth is d63e6bd93 (ADR-prover-graph-v1 D4 settle by removal, which proves a woken file whole again), and the "before" figures were CI's from 77840bb8e, a tree without the prover lane's commits 6116acf82..691993374; broke I5: the before/after pair was taken across two branches, not from aee878077^ and aee878077.
Comment: #4550 Measured 2026-12-21 (logic + rod `build --locked`, fresh cache, WORK_LOG summed). sv_cnf walks/asks: 96d83623f 1728/3370, bccc04a3b 1580/3024, 2a0b82eff 3100/6077, aee878077^ 3100/6077, aee878077 3100/6077, HEAD 3100/6077. The cheap tier adds nothing. The step is d63e6bd93: the settle worklist re-proves a whole file per round, so each logic file has 5 WORK lines where it had 3, and each walk is the same 686/1352. Fix: walk again only the bodies a removed claim reaches (D4's "exactly the programs whose facts carried it"), with #4044.
Comment: #4044 The D4 settle loop (panics.rs bounds_package_settle, d63e6bd93) proves a woken file whole again each round. That is about 1.8x the walks of seven packages/logic files (#4550: sv_cnf 1728 to 3100, sv_sat 2039 to 5201). Walking only the bodies a removed candidate reaches would bring them back.
Owner: none
Friction: no binary of an old commit was at hand, so I built each one in a profile dir of its own (target/bisect, 1.8 GB, deleted). The prover lane's commits between ledger regenerations do not build without lower-std (691993374, d63e6bd93, c38a3b427: E0425 on package_plan functions their lowered files lack), so the bisect stops at the ledger commits.
Disk freed: target/bisect 1.8G and the scratch trees deleted; target/nikaia-project-tests 1.7G; / 7.6G available. No large cache entries were created (the probes used their own temporary caches, now removed).
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfkyvaANYaLDjyWFkZ
Needs: #4044
