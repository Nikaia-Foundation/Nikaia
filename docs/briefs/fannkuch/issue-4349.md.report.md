Result: done
Files: none
Body: Nothing left to build, nothing committed: ba07f1d81 (on origin/develop) fixed this under #4355 and #4342, by keeping the check of `flip[i]`, its loop's only exit with a constant count, and proving the others (ADR-prover-checks-v2 D11). The assumption decided here on 2026-12-20 is not what was built: run 1 measured that `assert_unchecked` changes no instruction. tests/compiler/tests/bounds_loop_exit_kept.nika (with its .bounds) pins the fix. Re-measured because the merge a739bc079 raised WALK_VERSION: speed.nika's fannkuch_bytes counts 623,664,737 Ir (171.9 a permutation), against the issue's limit of 181.5 and 218.7 with every check of the loop proved.
Pushed: none
Tests: with target/bins/a739bc079071/nikaia (HEAD): `nikaia test --both-settings --project tests/compiler --filter` bounds_loop_exit_kept ok, bounds_array_moved_items ok; `check --bounds` on speed.nika keeps `flip[i]` at line 244 with the D11 reason; callgrind of `game 10` built with `RUSTFLAGS='-C overflow-checks=off' nikaia build --cpu=x86-64`, output Pfannkuchen(10) = 38. Fails-before not run: no change of this run to test
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: wrong I7: the cause the 2026-12-20 comment decided on (LLVM loses the range k < 16) is not it; the unroll hangs on the panicking exit of `flip[i]`'s check, the loop's only exit with a constant count
Comment: #4349 Checked again at a739bc079 (2026-12-23, after the merge of develop): 623,664,737 Ir, 171.9 instructions a permutation at x86-64, both tests green. Fixed by ba07f1d81 under #4355 and #4342; no commit will say `Fixes` for this issue, so it has to be closed by hand as completed, or it is queued again.
Friction: this issue was queued again although the previous run's comment said it was fixed and could be closed by hand: the driver closes only on a `Fixes` commit, so a `done` run without a commit leaves the issue open and `ready`
Disk freed: scratch build deleted; target/nikaia-project-tests 3.5G, / 11G free of 252G, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvE7rnvP9L6dcuVgGV
Supervisor: 2026-12-23: accepted; closed by hand as completed (fixed by ba07f1d81).
