Result: done
Files: scripts/drive.nika tests/compiler/tests/drive_merge_check.nika tests/compiler/tests/drive_merge_check.stdout
Commit: The short checks' clippy compiles as much at once as the memory holds
Body: The only red step, cargo clippy, was no lint and no compile error: the kernel killed both clippy-drivers on nikaia-compiler (dmesg, cgroup limit 13.4 GiB, 4.4 GiB each) while the other short checks ran beside them. #5079 capped the mark check's compiles only; the short checks' clippy now gets the same cap (CARGO_BUILD_JOBS from drive_check_builds, an outer value kept), 1 here. Part of #5079
Part: #5079
Pushed: local c7dc244918bd8ffda0b6243698c56a5eb897b64d
Tests: cargo clippy --all-targets -- -D warnings alone green (120 s, largest child 4626 MB, tree of ac42b8fc plus another session's uncommitted text_tiers edits); 55 drive_ tests green; drive_merge_check fails on HEAD's drive.nika (clippy compiles at once: unset); pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: #5079 The short checks' clippy was OOM-killed on 2026-12-26 (two clippy-drivers of 4.4 GiB, cgroup limit 13.4 GiB); it now has the mark check's job cap.
Friction: the shared checkout holds uncommitted edits of 12:34 that are not this run's (text_tiers.nika with its lowered files, and a known/ test moved into tests/, the work for #3954); left untouched and not committed
Disk freed: none; target/nikaia-project-tests 5.5G, 6.2G free on /
Reviewed: b63456ff3cf04ff723895e414c7204a7814b05a8e8c022503fe763892b44ff61
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtRknhwqsENZBbw9yX
