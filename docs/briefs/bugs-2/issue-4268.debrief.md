1. **Most turns:** finding which commit fixed the probe. It passed on the first check, but the fix was in `text_tiers.nika` while I read the history of `keeps.nika` and `check_core_stmt.nika`. Intersecting the red and green shas from the queue reports found it.
2. **Looked up:** which binaries were red or green (the `queue reports of <lane>` commits), ADR-views-v5 D5/D12/D23, and that #4867 already covers the two-fields-deep refusal.
3. **Checks:** the probe on four binaries, about 20 neighbour shapes, the new test plus five touched ones with `--both-settings`, pre-push without `expectations` (it skipped). Wasted: one neighbour round cut by `head -9`, which hid an NK1104 until the bless, and one probe call that failed on a path clash of mine. Not run: the new test on an unfixed compiler, and 3325d3109 built with rustc 1.100.1.
4. **One change:** for a probe that already passes, `builder.md` should say to search `git log --grep` for the failing test's name first. 0c823dc6f names `let_moved_read_again` in its message; my early `--grep` covered only issue numbers and the toolchain.
5. **The issue lacked:**
   - `wrong I7`: the suspected toolchain change 4d56137e6 is not the cause; the tests were red at e6ce298a5, which lacks it.
   - `broke I13`: the fix 0c823dc6f (2026-12-20) was already on `develop` and not recorded.
   - `rules-gap`: the settling check needs a build of an old commit, which `builder.md` forbids (no clone, no second `target/`).
   - `knowledge: Probes | The driver's queue reports hold red and green results per commit, enough to bracket a fix without building.`
6. **Traps:**
   - Fact: Probes | When an issue's probe already passes, run `git log --grep=<failing test's name>` before reading any file's history.
   - Fact: Probes | Read a probe's whole output before blessing it, since `head` can hide a second, false refusal behind the expected one.
   - Fact: Lowering and lower-std | A refused program writes no `nikaia.contracts`, so its `keeps` column cannot be read from `nikaia lower`.
7. **Same area (views and keeps):**
   - Fact: Views and keeps | Whether a `let` over a parameter's place counts as a view is decided in `hb_root_within` (`text_tiers.nika`), and whether the parameter is kept in `reached_of` (`keeps.nika`).
   - Fact: Views and keeps | `let k = p.q.items; return k` draws a false NK1104 while `let k = p.items` runs (2026-12-24, bcc80ab4e); reported on #4867, cause in `reached_of` suspected, not traced.
