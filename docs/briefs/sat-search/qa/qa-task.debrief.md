**(1) Cost:** waiting, not turns. The ledger refresh took 6m51s and `ledgers --check` plus the work gate about 6 minutes; the diagnosis took only a few calls.

**(2) Lookups:** `value` is now two `u8` slots per atom (read from commit 9344ccf4e6). How the driver runs `logic-sound` (on a copy) and the ledger check (with `--exe` and a relative work log) came from `scripts/drive.nika`.

**(3) Checks:** I ran the `logic-sound` tests, the ledger refresh, `ledgers --check`, the work gate and pre-push, all green on the lane's HEAD, not on a merge with `develop`. The one wasted call was a work gate that refused a log path under `/tmp`. The driver will rerun the ledger steps anyway, though the QA rules only require the failing steps.

**(4) One change:** have `qa-input.txt` put each red step's `^error` lines first. Its log tail showed only NK1261 warnings, and the NK1102 cause was in `check.log`.

**(5) Issue:**
- `knowledge: Core | packages/logic-sound calls pub functions of packages/logic, so a signature change there needs nikaia test --project packages/logic-sound, which logic's own tests do not cover.`

**(6) Traps:**
- `Fact: Core | workgate.nika --log takes only a relative path below the working directory, so write NIKAIA_WORK_LOG's log there or copy it under target/.`
- `Fact: Core | nikaia fmt on packages/logic-sound/src/main.nika also rewraps two older sv_sound_farkas calls (2026-12-26, commit 399d0f98), so commit only your own hunks.`

**(7) Work area:**
- `Fact: CI and caches | ledgers.nika -- --refresh took 6m51s wall with a mostly warm cache (2026-12-26, lane HEAD d8844fdf59).`
- `Fact: CI and caches | nikaia test --project packages/logic-sound on a copy took 55 s and passed 18 tests (2026-12-26, commit 399d0f98).`
