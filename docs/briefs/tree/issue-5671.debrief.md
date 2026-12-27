1. **Cost:** reading the merge code in `scripts/drive.nika` (about 1,000 lines over several calls), then four short rounds over slips in my own new test and one type error (NK2105, NK1184, NK1185). The longest single wait was the `--filter drive` run, 4 min 32 s.
2. **Looked up:** how `.bounds` conflicts pass through `drive_merge_try`, `drive_merge_relower` and `drive_merge_regenerate`; that a re-count needs BUILD to equal `drive_merge_build()`; the output format of `unproved.nika`. No ADR was needed.
3. **Checks:** the new test, the same test against HEAD's `drive.nika` (failed, as it should), 59 `drive` tests, 4 `drive_merge` tests after a comment edit, warnings, pre-push, and `unproved.nika --check` on std's runtime. Wasted: the first blessed run, which recorded a driver that did not compile, because I had cut `nikaia check` at 40 lines of warnings and missed the error. No merge of the real compiler package was run.
4. **One change:** `builder.md` should say to check a script with `nikaia check FILE 2>&1 | grep -A8 '^error'` before running its test.
5. **Issue lacked:**
   - `broke I11`: it did not say whether the integrator's `--queue-merge` is in scope. I left it out, so it still skips a lane whose ledger conflicts.
   - `knowledge: Scripts | A merge step in drive.nika that needs the merged compiler runs only where BUILD equals drive_merge_build(), so its test passes that exact string and puts a stub cargo on PATH.`
6. **Traps:**
   - `Fact: Scripts | nikaia check scripts/drive.nika prints many NK1350/NK1308 warnings, so filter for ^error before believing it passes.`
   - `Fact: Scripts | A test that runs a script and prints only its stdout can bless a script that does not compile, so read the blessed .stdout for an empty body and exit 1.`
   - `Fact: Scripts | scripts/drive.nika is not in nikaia fmt form at HEAD (2026-12-27, c89acd8123), so run fmt on a scratch copy only.`
7. **Same area (driver merges):**
   - `Fact: Driver merges | A file whose conflict the merge settles by writing it again is named in drive_is_remade, and both retry loops of drive_merge_regenerate must skip it if its settled text has to survive.`
   - `Fact: Driver merges | nikaia test --filter drive runs 59 tests in 4 min 32 s, drive_merge_unproved alone took 41 s when first compiled (2026-12-27, the tree of 43f8f113 before its last comment edit).`
   - `Fact: Driver merges | unproved.nika --check on crates/nikaia-std/src/runtime took 2.0 s and counted index 6, overflow 48, division 1 (2026-12-27, the tree of 43f8f113).`
