Result: done
Files: none
Commit: none
Body: Already fixed on develop by ba07f1d810 ("bounds walk: a local Array's literal bounds its moved items, and a check that is its loop's only constant exit stays"), which carries both #4342's fix and #4355's; it says "Fixes #4355, #4342" and only mentions #4349, so nothing closed this one. No commit of my own: the pinning test came with that commit. Re-measured at a4487ff34, benches/game/fannkuch-redux/speed.nika with game.nika's manifest, `RUSTFLAGS='-C overflow-checks=off' nikaia build --cpu=x86-64`, callgrind on `game 10`: 623,690,730 Ir, 171.9 a permutation (target at most 181.5, control 174.2). objdump shows the unrolled reversal (`cmp $5/$7/$9/$b/$d,%dil`), `--bounds` names flip[i] on line 240 as kept. The supervisor's first item (an assumption at the read) does not hold: four variants of the generated Rust, one toolchain, x86-64: check kept 623,896,469 (171.9); all proved 799,867,297 (220.4); all proved + `assert_unchecked(k >= 0 && k < 16)` at both reads of k 799,858,648 (220.4); all proved + `assert_unchecked((i as usize) < 16)` before flip[i] 799,859,163 (220.4). The last three keep the generic loop (no `cmp $N,%dil` exit chain): `while i < j` has no exit with a constant count, and an assumption is a fact, not an exit. ADR-prover-checks-v2 D11 records that rule.
Pushed: none
Tests: `nikaia test --both-settings --project tests/compiler` with filters bounds_loop_exit_kept (pins the kept check) and short_copy_loop: 1 passed each, on HEAD's $NIKAIA_OLD. Not run on the tree before ba07f1d810 (no such binary here). No suite, build or lower-std run: nothing changed.
Gate: green
Deviation: the assumption at the read (`let k = flip[0]`) is not built: measured, it restores nothing; the kept check of #4355 is the form on develop.
Found: none
Needs: none
Changelog: none
Issue: wrong I7: the decision's assumed remedy (`assert_unchecked` of the bound where k is read) leaves 220.4 instructions a permutation, as all proved; only the kept check restores the unrolling (171.9)
Comment: #4349 Fixed on develop by ba07f1d810 (with #4355 and #4342), pinned by tests/compiler/tests/bounds_loop_exit_kept.nika. Re-measured at a4487ff34, x86-64, n 10: 171.9 instructions a permutation (181.5 before #4342, 220.4 with every check of the loop proved away). `assert_unchecked` at the read of k, or of i at the access, measures 220.4 too, so it is not the remedy. Nothing is left to build; no commit says `Fixes` for this issue, so it can be closed by hand as completed.
Friction: docs/briefs/fannkuch/issue-4342.fix.diff, which the issue's comment names, is not in this checkout (docs/briefs is untracked); not needed, since it landed in ba07f1d810.
Disk freed: scratch project removed; target/nikaia-project-tests 3.9G, 8.3G free on /; no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Supervisor: accepted; comment posted, #4349 closed as completed.
