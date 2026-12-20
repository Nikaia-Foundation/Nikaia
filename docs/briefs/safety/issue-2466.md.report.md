Result: done
Files: scripts/drive.nika
Commit: drive: pass the issue body to issue-check on standard input
Fixes: #2466
Changelog: none
Reviewed: c87bcf12eef63262fccf9f89e7c2ab59c1df61cc937c67735fa4abb93a354bcc
Pushed: local a22862132cbf7e092c2591fc82e60fe80622c8b4
Body: three commits. (1) drive: drive_issue_check returns one finding `issue-check failed to run: <line>` when the script fails without printing findings (the first `error`/`Error` line of stderr, else the first non-empty stderr/stdout line, else `exit N`; a leading compiler warning is skipped so it does not hide the cause); such an issue is printed `SKIPPED #N issue-check: issue-check failed to run: ...` and only held back: no `ready`->`decision` swap and no comment in the queue walk or in --queue-check, since its form is not at fault and a broken script would otherwise relabel every ready issue; NIKAIA_DRIVE_ISSUE_CHECK names another script (the test's broken one). (2) issue-check: `--body -` reads the body with io::read_to_string(); docs/issues.md line 6 now says `--body - < FILE`; NK1385 in check_unbracketed fixed (`String(capacity: text.len())`), so stderr holds no warning but NK1308. (3) drive passes the body with `stdin: process::Input::Text(body)` and `--body -`; mktemp, fs::write under Root::Anywhere and rm -f removed.
Tests: drive_issue_check (extended: a --queue-check run with a broken check script gives `SKIPPED #35 issue-check: issue-check failed to run: error[NK1103]: ...`; stdin runs of the good and bad bodies give the same rows as the file runs; old rows unchanged) and drive_queue_waits pass on target/fast/nikaia; fails-before: HEAD's drive.nika, its script path pointed at the same broken script, printed `QUEUE #35`; pre-push green on each step.
Gate: green
Deviation: issue-check still prints warning[NK1308] with `--body -`, since the warning is drawn at build time by the `--body FILE` branch (scripts/issue-check.nika:209, fs::read_to_string under fs::Root::Anywhere), which the issue keeps working as today until "How single-file scripts/*.nika satisfy the raw path sink check without a manifest" (#2443) decides; once NK1308 denies, the script will still not build until that branch changes.
Found: none
Needs: none
Issue: broke I8: *Done when* asks for `--body -` without an NK1308 warning while *Files and limits* keeps `--body FILE` working as today, and NK1308 is a build-time warning on that branch, so both cannot hold before #2443 decides
Comment: #2443 issue-check now reads its body from stdin with `--body -` and the driver uses only that form (#2466); the remaining NK1308 site is the `--body FILE` branch at scripts/issue-check.nika:209, which still draws the warning on every run, also with `--body -`.
Friction: none
Disk freed: none; target/nikaia-project-tests 1.6G, / 14G free; no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
Supervisor: 2026-11-22: auto-accepted (Result/Deviation as written)
