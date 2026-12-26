1. **Most time:** waiting for the clippy rerun (2m01s). Little else cost much; the OOM showed in the log's first screen as `signal: 9, SIGKILL`.
2. **Looked up:** how `drive.nika` schedules the short-check steps (`drive_beside_start`, `drive_beside_judged`, `drive_check_judge`), and the kernel's OOM record in `dmesg`.
3. **Checks:** only `cargo clippy --all-targets -- -D warnings` on `e90b7ab785`, exit 0; none wasted. I did not run pre-push or any tests, since nothing changed.
4. **Best change:** the QA template should say that a red step ending in SIGKILL is a machine kill: check `dmesg` and rerun that step alone before reading briefs or reports.
5. `complete`
6. `Fact: Core | A red short-check step whose output says "signal: 9, SIGKILL" was most likely the cgroup's memory limit (dmesg shows "Memory cgroup out of memory"), so rerun that step alone before looking for a cause in the commits.`
7. `Fact: CI and caches | The driver's short checks run unproved, logic-sound, perfgate, workspace tests and clippy beside ledgers --check (scripts/drive.nika, drive_beside_start); on 2026-12-26 at e90b7ab785 they passed the 14002172 kB cgroup limit and clippy was killed after 1401 s, while clippy alone took 2m01s.`
