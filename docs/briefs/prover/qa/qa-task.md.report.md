Result: blocked
Files: none
Commit: none
Body: The work gate stays red and nothing was committed. Questions (`asks`) on the unpushed HEAD e7c42d88fd / CI of origin/develop ce148c95d9 (run 51474057147, job 159072142346, green) / benches/work.baseline: sv_fast 6646/3977/3984, sv_num 3349/3186/2200, sv_pre 4159/3800/3150, sv_row 4599/4180/3438. Walks are unchanged or about unchanged against develop (1067, 2072, 1350 vs 1362, 705 vs 687). The gate is red above +25 % and +1000: by questions, sv_fast is over by 2662, num by 1149, pre by 1009, row by 1161; develop passes num, pre and row only because they sit under +1000.
Fixes: none
Pushed: none
Tests: workgate on target/drive-work.log red on the same four files; `nikaia check` of a clean copy of packages/logic gives the same per-pass lines for the four files with the binaries of b84a53ca93, 666d082714 and e7c42d88fd (sv_pre walks 375 vs 371), so e7c42d88fd, f84fe8cd21 and the three prover commits merged after b84a53ca93 do not add the sv_fast, num or row work.
Gate: red
Deviation: no code fix tried: the extra questions come from somewhere among the dozens of prover commits of origin/develop..b84a53ca93 (WALK_VERSION 16.6 on develop, 38.1 at HEAD), and finding which one needs a cold compiler build per bisect step.
Found: the bounds walk asks more questions on packages/logic/src/sv_fast.nika since the unpushed prover batch: `WORK` sum 6646 asks at e7c42d88fd (per pass 2053, check pass 3 times, test pass 487) against 3977 at origin/develop ce148c95d9, walks 1067 on both. Measure: `NIKAIA_WORK_LOG=W NIKAIA_CACHE_DIR=<empty dir> nikaia check src/main.nika` in a copy of packages/logic (340 s), then the sv_fast lines of W. Should be: no more than +25 % or +1000 over benches/work.baseline line 3984. Cause unknown (aa345fecdb, which tries the invariant past a loop in full, is suspected; a binary before and after it would settle it).
Needs: owner decision: the four lines of benches/work.baseline for packages/logic are over, and QA may not raise them. Either the raise is allowed (the file's header says the owner left a raise to the red lane since 2026-12-23) with the figures above, or the batch waits until the prover's added questions are found and cut.
Changelog: none
Issue: complete
Owner: May the work baseline for four solver files in packages/logic be raised to what the unpushed prover batch measures (sv_fast 6646 questions, up from 3984), or must the prover's extra questions be cut before the push?
Comment: none
Friction: suite.log holds only the tail of the workgate output, so the four red files' figures were cut off and had to be re-read from target/drive-work.log.
Disk freed: none (removed only this run's scratch copies); target/nikaia-project-tests 5.2G, / 8.2G free, no new cache entry from this run
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfkyvaANYaLDjyWFkZ
