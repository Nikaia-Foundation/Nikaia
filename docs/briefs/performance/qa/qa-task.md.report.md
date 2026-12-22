Result: partial
Files: none
Commit: none
Body: nothing committed. perfgate's x86 rows check.gate +51.4 % and check.chain +3.6 % are not caused by an unpushed commit: 84d0b773a already removed 385382f46's cost (check.chain 560.7M, check.gate 1030.9M real instructions, same as ebed2321c before it; I measured 1,030,985,457 under NIKAIA_FRESH_WALKS=1 with the release binary). The only prover change in the batch, 9fd5bb6ce, changes 30 of 12,180 walks. The profile of check.gate is all bounding_stmts (the prover), none in cache_settle.
Fixes: none
Pushed: none
Tests: nikaia run scripts/perfgate.nika -- --only check.gate,check.chain on HEAD: red, reproduced (2061890928 vs 1361648687; 1121141156 vs 1082438762)
Gate: green
Deviation: none
Found: perfgate.nika summed() adds the `summary:` and the `totals:` line of every callgrind file, so each x86 count is twice the real instructions. Probe: `NIKAIA_FRESH_WALKS=1 valgrind --tool=callgrind --branch-sim=yes target/release/nikaia check --bounds scripts/gate.nika` prints I refs 1,030,985,457 and its file has `summary: 1030945464` and `totals: 1030945464`; perfgate prints PERF check.gate 2061890928. Recent x86 rows (brc.nikaia 32.66M vs perf-aarch64 17.4M, check.drive 66.3G vs 34.4G) were blessed in that doubled unit, check.gate's 1361648687 (5cc2e204a, 2026-12-03, plain callgrind, arm64 1312766100 then) in the real unit, so the gate row compares two units; suspected cause: `grep -E '^(totals|summary):'` in summed(), traced; fixing it halves every x86 row, so every x86 line of perf.baseline needs re-recording in the same commit, no decision yet whether that counts as a raise.
Needs: owner decision: check.gate's x86 baseline must be re-recorded (real count 1030.9M is 24 % under its 1361.6M, but 2061.9M in perfgate's doubled unit) and check.chain's (560.6M real vs 541.2M, +3.6 %, from pushed commits, x86 not gated before d85f3be70 on 2026-12-20; arm64 was raised +22 % on 2026-12-19 by the red lane); both need a bless, which the rule on baselines forbids me.
Changelog: none
Issue: complete
Friction: no x86 binary of a commit before the batch under target/bins, so the 3.6 % of check.chain could not be placed on a commit without a second cold build.
Disk freed: none
Attribution:
Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
