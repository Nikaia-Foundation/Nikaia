1. **Most time:** waiting about 10 minutes for the isolated unproved check, which itself took 111 s because I slept past it. Next was reading `check.log`, where warnings and a recovered merge's E0425 errors buried the red step.
2. **Looked up:** how `drive_watch_tests` schedules its steps, what `drive_check_repair` does after QA, and the cgroup limit and OOM kill in `dmesg`.
3. **Checks:** only `unproved.nika --check --package crates/nikaia-compiler/src`, and it was needed. I ran no build, pre-push or tests, since nothing changed.
4. **One change:** `qa-task.md` should say that a red step with an empty `failed:` message means checking `dmesg | grep oom-kill` first, then rerunning that step alone.
5. **The input lacked:**
   - `rules-gap`: the input did not say whether the failed step's process was killed (exit code or signal).
   - `knowledge: Core | In check.log, rustc errors before "re-lowered from ours" belong to the merge's first attempt and are not the red step.`
6. Fact: Core | `nikaia check failed:` with empty stderr from `scripts/unproved.nika` means the check was killed (look at `dmesg | grep oom-kill`), so rerun it alone with `--package` before suspecting a commit.
7. Fact: CI and caches | The driver's short check runs unproved, logic-sound, perfgate, workspace tests, clippy and ledgers side by side under a 14002172 kB cgroup limit, and was OOM-killed once (2026-12-25, 4184f401).
   Fact: Ledger and bounds proofs | `nikaia run scripts/unproved.nika -- --check --package crates/nikaia-compiler/src` alone took 111 s with 2711 MB peak RSS and gave index 969, overflow 963, division 3 (2026-12-25, 4500fcafd7).
