Result: done
Files: scripts/drive.nika tests/compiler/tests/drive_known.nika tests/compiler/tests/drive_known.stdout tests/compiler/tests/drive_actions.stdout
Commit: drive: run nikaia test --known before each push and commit what it moves
Body: drive_launch, after green short checks of a batch that is not documentation or helper scripts alone, runs drive_known_own (`nikaia test --known` in tests/compiler with the driver's own compiler copy), logs `KNOWN timing <s> s`, commits each moved known test alone as `known: <name>.nika passes, moved into tests/` (`git commit -- PATHS`, so another agent's staged file stays staged), puts `Fixes #N` on the last moved test of each issue the report says no known defect names any more, logs `KNOWN moved <name>.nika (#N)`, and lands the new HEAD. The `--known COMMAND` subcommand runs the step alone; the test runs it with a stub. The first commit, made by hand, moved the three known tests already passing on develop (its message closes #2868 and #3394).
Fixes: #3667
Pushed: local bf69ff7b4b09bfda3307a1aaae926d40ae22c5b7
Tests: drive_known (new) and drive_actions (dry-run text re-blessed) green; the 47 tests/compiler tests that name drive.nika run with $NIKAIA_OLD: 46 green, run_by_relative_and_absolute_path_compiles_once red (it prints `compiled programs: 1` for 2, a count of its own program in the shared run cache; it never runs drive.nika, so not this change); `nikaia test --known` by hand: 36 run, 3 moved, 23 s (2026-12-13, a147442e8); no fails-before run: `--known` is a new subcommand, which HEAD's drive.nika does not have
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: The driver moves fixed known defects into tests/ by itself: before each push it runs `nikaia test --known`, commits each test that now passes alone and puts `Fixes #N` on the commit that moves an issue's last known test, so the push closes it.
Issue: complete
Owner: none
Comment: #2868 Its known test `a_bare_block_ending_in_a_call_with_a_value_runs` passes on develop (a147442e8) and moved into tests/ in "known: three known tests pass, moved into tests/", which says Fixes #2868.
Friction: `nikaia fmt scripts/drive.nika` rewrote the whole file (drive.nika is not in fmt's style), so the diff had to be rebuilt from HEAD with only the new hunks
Disk freed: none (target/nikaia-project-tests 4.2G, / 8.4G free; no new entry over 100 MB)
Reviewed: c9447d103abe8d30040c1597504baee29f7bcbe163f0beee6d6350d5733d1727
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwSpspVvrTQMgwWNUS
