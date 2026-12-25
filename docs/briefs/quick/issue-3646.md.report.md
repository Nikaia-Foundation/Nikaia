Result: done
Files: scripts/commit.nika tests/compiler/tests/commit_fixes_and_part.nika tests/compiler/tests/commit_fixes_and_part.stdout
Commit: commit.nika writes every Fixes: and Part: line and reads a report below $TMPDIR
Body: The message gets one `Fixes ...` / `Part of ...` line per report line, in order (`none` skipped; `Fixes #A, #B` stays verbatim, as fixed-issues.nika reads it). A REPORT starting with `$TMPDIR/` (else `/tmp/`, where a session's scratchpad lies) is read and written under `Root::Dir($TMPDIR)`, any other under `Dir(".")` as before; a report that cannot be read is refused with the rule, which the usage line prints too.
Fixes: #3646
Pushed: local c12a7d6b0fd7c656039f418156d5df599d1b4100
Tests: new tests/compiler/tests/commit_fixes_and_part (both settings, passes; HEAD's commit.nika on the same report writes only `Fixes #1` and drops `Part of #2`); the 13 commit_* tests and drive_scripts_only pass; pre-push green (its NK1308 warning on pre-push.nika:636 is not from this change)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: `scripts/commit.nika` takes any number of `Fixes:` and `Part:` lines and a report in the session scratchpad under `$TMPDIR`; elsewhere outside the repository it refuses with that rule.
Issue: complete
Friction: none
Disk freed: none (target/nikaia-project-tests 433M, 48G free, no new entry over 100 MB)
Reviewed: 36c23dbac9918dedb52bebb0c76c9b62409258e80156716593da1899010ada6c
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx7GuZeyoBgsidSUJk
