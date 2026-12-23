Result: blocked
Body: Nothing committed. The batch is not the cause of brc.nikaia +1.08 %: on this machine (callgrind x86_64, 4 cores, 2026-12-23) HEAD 3b72937a counts 16,295,023-16,317,887, develop's std with HEAD's compiler 16,306,592, compiler+std of 97c5decdfe 16,306,885 (its message records 15,972,396), and compiler+std of 894bf892a3, which recorded the baseline 16,120,481, counts 16,461,982 (+2.1 %).
Tests: perfgate --only n-body,spectral,fannkuch,brc at HEAD: only brc.nikaia red (+1.09 %); brc.rust +0.19 %, n-body -0.24 %, spectral -0.34 %, fannkuch -3.75 %
Gate: green
Deviation: built the compiler of 97c5decdfe and 894bf892a3 in a scratch target directory to measure them, deleted afterwards
Found: perfgate row brc.nikaia (benches/perf.baseline, limit 16,281,686) depends on the machine, no decision yet: after `target/release/nikaia run scripts/perfgate.nika -- --only brc`, `cd target/perfgate && NIKAIA_RUNTIME_CONFIG=$PWD/brc/runtime.toml taskset -c CPUS valgrind --tool=callgrind bin/brc measurements.txt` collects 16,253,003 (CPUS=0), 16,278,910 (0,1), 16,275,411 (0,1,2), 16,318,999 (0-3); the baseline's own commit 894bf892a3 counts 16,461,982 here; core count explains up to 66k (measured), the rest of the offset has unknown cause; expected: the same code gets the same verdict on every machine that runs the gate
Needs: owner decision: the lane's short check stays red on this machine although HEAD counts less than the baseline's commit does here; the choices are a per-machine basis or a fixed core set for brc.nikaia, a re-record (a raise, which only the owner may allow), or an order to take at least 40k instructions out of brc
Changelog: none
Issue: complete
Friction: callgrind counts of the multi-threaded brc.nikaia vary with core count and machine, so a commit's recorded figure (97c5decdfe: 15,972,396) cannot be reproduced and reads as a regression
Disk freed: scratch compiler target and trees under /tmp/qa-brc removed
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx1WsxcgRCme3g4Utf
