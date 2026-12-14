1. **Most cost:** almost nothing. The run took about 7 turns. One turn was lost because the issue's probe was refused with NK1117 (it lacks `use std::time`).
2. **Looked up:** whether a later commit had already fixed the hang (`git log --grep` on `limit: 1`). I also looked up how a test sets user-pool: the `NIKAIA_RUNTIME_CONFIG` toml.
3. **Checks run:** the probe, the `git log` search, reading the existing test, and one `nikaia test --filter` run. None was wasted. The first probe was refused only because of the issue's missing `use` line.
4. **Change that would have saved the most:** when the driver files a `Found:`, it could search `git log` for later `Fixes #N` commits that share its test name or probe text. It would then mark the new issue as a possible duplicate (#3396 was filed and fixed in parallel with #3393).
5. **What the issue lacked:**
   - `broke I5`: the probe as written does not run, because it is missing `use std::time` (NK1117).
   - `wrong I7`: the issue suspected `gate.rs` `Frame::give_back`. The real cause was the emitter lowering `x.join()` as `.on_line` (`Waiting::pumping`) in `emit_core_args.nika`.
   - `rules-gap`: no rule asks the driver to check for a duplicate issue filed from the same run's `Found:`.
6. **Traps for the next builder:**
   - Fact: Probes | A test or probe sets user-pool 1 or 2 through `NIKAIA_RUNTIME_CONFIG` pointing at a toml file holding `user-pool = N`.
   - Fact: Core | An issue filed from a `Found:` may already be fixed under another number; `git log -400 --grep` on the probe's words (e.g. `limit: 1`) finds that commit in one call.
7. **Work area (async, limit gates):**
   - Fact: async | An explicit `x.join()` under `async(limit: n)` is lowered by `emit_async_child_wait` (`emit_core_args.nika`) to `OnLine::waited_on` in `task/gate.rs`, which gives the task's places back through `Waiting::during` (ADR-async-v7 D38). Checked 2026-12-12 at 8ec8482ee.
