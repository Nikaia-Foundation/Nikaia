Result: blocked
Files: none
Commit: none
Body: brc.nikaia is red without this batch: per run 16.46M (c6bf03877's crates), 16.47M (894bf892a's, on origin/develop), 16.51M (7b83a419e); baseline 16.12M, limit 16.28M; 82% of it is the generated grammar loop in winnow_grammar_rt::rt::accepted. check.gate/check.chain are green by hand at 7b83a419e (-3.4%, -2.1%); only the driver's run counts chain +5.6%
Pushed: none
Tests: perfgate --only brc.nikaia,check.gate,check.chain by hand (target/fast, target/bins/7b83a419e210, driver's environment): check.gate -3.3%, check.chain -2.0%, brc.nikaia +2.17% over 1% each time
Gate: green
Deviation: none
Found: perfgate compile rows count about 44M Ir more per `check` process inside the driver's short checks than by hand on the same target/release/nikaia (`nikaia run scripts/perfgate.nika -- --only check.gate,check.chain`: driver 2144815572 and 1213394826, hand 2054296726 and 1125309050; 4f3d5ee93 saw 20M per process); cause unknown: the driver's /proc environ, the `sh -c` chain, setsid, stdin /dev/null and an empty user cache do not reproduce it
Found: benches/perf.baseline brc.nikaia 32240962 (894bf892a) does not reproduce on origin/develop's code: `nikaia run scripts/perfgate.nika -- --only brc.nikaia` reads about 32940000 (+2.17%, limit 1%), so every batch whose short checks run perfgate is red; suspected a count taken before the winnow-grammar pin moves (settle: count brc built by origin/develop's own compiler); no decision yet
Needs: owner decision: brc.nikaia is over a baseline that may not be raised and has no small fix in this batch (the hot loop is winnow-grammar's); the fannkuch lane cannot push until brc.nikaia is re-settled or made cheaper on develop, and check.chain's driver-only excess is gone
Changelog: none
Issue: complete
Owner: brc.nikaia's recorded count does not reproduce on develop: should the red lane re-measure it (which may mean a higher figure, which only you may allow), or should the parser be made cheaper first?
Friction: the same red came to QA twice; the driver keeps no callgrind output or per-process counts of its perfgate run, so its excess over a run by hand cannot be profiled
Disk freed: none
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvE7rnvP9L6dcuVgGV
