1. **Most time:** waiting on runs (clippy 120 s, 55 `drive_` tests) and reading `drive.nika`; `nikaia fmt` also re-flowed all of it, so I had to restore it and re-apply my change.
2. **Looked up:** where the short checks start their steps (`drive_watch_tests` in `scripts/drive.nika`), #5079's job cap (`drive_check_builds`), and the cgroup's OOM record in `dmesg`.
3. **Checks:** clippy alone, the new assertion failing on HEAD's `drive.nika`, the `drive_` tests, warnings and pre-push all told me something; none was wasted.
4. **One change:** the QA brief should say that "could not compile" with `signal: 9` and no diagnostic is an out-of-memory kill: check `dmesg`, then run that step alone.
5. **The input lacked:**
   - `rules-gap`: the summary showed only "could not compile", with the SIGKILL buried at the end of very long `Caused by` lines.
   - `rules-gap`: nothing said whose the uncommitted `text_tiers` edits in the shared checkout were.
6. Traps:
   - `Fact: Core | a red short check with "signal: 9, SIGKILL" and no diagnostic is the memory cgroup's limit: confirm with dmesg, not by searching the code.`
   - `Fact: Scripts | nikaia fmt re-flows all of scripts/drive.nika (about 2600 changed lines), so do not run it on that file for a small change.`
   - `Fact: Scripts | drive.nika's short checks (drive_watch_tests) start clippy, workspace tests, unproved, logic-sound and perfgate side by side, so a new step there adds to peak memory.`
7. Work area:
   - `Fact: CI and caches | cargo clippy --all-targets alone: 120 s, largest child 4626 MB; two clippy-drivers on nikaia-compiler at about 4.4 GiB each were killed under a 13.4 GiB cgroup limit beside the other checks (2026-12-26, ac42b8fc; fix c7dc2449).`
