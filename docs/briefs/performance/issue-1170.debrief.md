1. **Most cost:** almost nothing. About 8 turns went to finding out that all three items had already landed under #1182 and #1859 without `Fixes #1170`.
2. **Looked up:** whether std already had a lossy decode or a raw write (grep of `std.contracts`, the spec and `tests/compiler/tests`), and where `project_tests_report_failures` lives. The brief could have run `git log --grep` on the key names, or on the issue's own words, before queueing the issue.
3. **Checks run:** the two existing tests on `$NIKAIA_OLD`, 2 passed, which was useful. I also ran the disk figures. Wasted: grepping `docs/issues.md` for the rule headings at the end. I did no build and no `lower-std`.
4. **One change:** the driver should check whether an issue is already done before queueing it, for example by grepping the tests and std for the names in its *To build*. Failing that, builder.md should say: "a `ready` issue older than about 500 versions: check that it is not already done (`git log -400 --grep` of its key terms) before planning".
5. **What the issue lacked:**
   - `broke I5`: it had no probe that runs today. Running one would have shown that the forms exist (`b.text_lossy()`, `print(Bytes(...))`).
   - `broke I13`: the issue was not updated when #1182 and #1859 built its items, so it stayed `ready` after it was done.
   - `rules-gap`: no rule asks the supervisor, when it re-labels an old issue `ready`, to check that it is not already done.
6. **Traps for the next builder:**
   - Fact: Core | A `ready` issue filed long ago may be done already under other issue numbers. Grep `std.contracts`, the spec and `tests/compiler/tests` for its forms before planning; if they are there, report done with a `Comment: #N` asking to close it.
   - Fact: Core | A run with nothing to commit (`Result: done` with no commit) writes `Pushed: none`. The issue is closed through `Comment: #N`, since no commit carries `Fixes #N`.
7. **For the next builder in this area (std bytes and the test runner):**
   - Fact: Tests and the gate | `Bytes.text_lossy()` (b3572097d) and `print`/`println` of `Bytes` (82f5e63ca) are tested by `bytes_text_lossy_replaces_what_is_not_utf8` and `print_bytes_writes_them_unchanged`. Both passed on dbdd83689 (2026-12-15).
   - Fact: Tests and the gate | The failures report of `nikaia test` is `project_tests_report_failures` in `crates/nikaia-compiler/src/project_tests.nika`. `run_tests` in `crates/nikaia/src/project.rs` only calls it (47eeed2c6).
