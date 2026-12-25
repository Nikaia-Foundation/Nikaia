1. **Time:** builds and driver checks, at roughly 9–10 minutes each, plus one wasted measurement of `develop` against a warm proof cache (912 M instead of 1115.8 M). `nikaia fmt` also re-indented `views.nika`, which cost a restore and another `lower-std`.
2. **Looked up:** how `perfgate` counts a compile row (empty `NIKAIA_CACHE_DIR`, `NIKAIA_FRESH_WALKS=1`, release build, count per token), and that x86 perf was skipped on `develop`'s CI run.
3. **Checks:** view-test filters, `it views::`, clippy, pre-push, `perfgate` (two rows) and `unproved.nika --check` were all useful. The hand count of `unproved` lines for `views.nika` was wasted, as was the first pair of callgrind runs.
4. **One change:** `qa-task.md` should give the command that reproduces a red perf row by hand, and `develop`'s own figure for that row.
5. **The work order lacked:**
   - `rules-gap`: no `develop`-only figure for `check.gate`, so lane and `develop` could not be told apart without a build.
   - `knowledge: CI and caches | A compile row's count matches the gate only with an empty NIKAIA_CACHE_DIR and NIKAIA_FRESH_WALKS=1.`
6. **Traps:**
   - `Fact: Core | nikaia fmt on views.nika re-indents some 200 unrelated lines (seen 2026-12-24, on 7c1f33d8f3), so keep only your own hunks and run lower-std again.`
   - `Fact: Core | A set built in views::result_package over every ledger method costs every check (+10.6 M instructions on gate.frozen), so answer rare questions at the call that asks.`
7. **Work area:**
   - `Fact: CI and caches | Perf gate by hand: nikaia run scripts/perfgate.nika -- --only check.gate,check.chain (rows and baseline in benches/perf.baseline).`
   - `Fact: CI and caches | check.gate on x86, 2026-12-24, 0fe9025e33: 1115.8 M, 38309 per token, +1.51 % of the 2 % allowed; before the fix (7c1f33d8f3) 1126.5 M, +2.48 %.`
   - `Fact: CI and caches | CI run 51634712706 (2026-12-24, ci/integrator) ran the aarch64 perf job only and skipped x86, so a green develop does not show its x86 figure.`
