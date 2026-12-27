1. **Cost:** the two build cycles. The first took 8m55s and the second about 8 minutes. The second was needed because I only looked at which warnings the batch itself makes after the first build (`pub` error sums, `__NikaiaThrows_…`). The rest was cheap.
2. **Looked up:** how `nikaia test` batches, keeps and takes runs (`project_tests.nika`, `project_batch.nika`, `project_test_runs.nika`, `project_drive_test_keys`), and where the batch's files lie. I first searched `target/nikaia-project-tests`, but they are in `/root/.cache/nikaia/test-places`.
3. **Checks:** the known defect before and after, 140 then 163 touched programs at both settings, `lower-std` twice, clippy, 43 Rust tests, and pre-push (1289 expectations). Wasted: one clippy run piped into `head`, which cut it off, and one probe with a type error. I did not run `unproved.nika`; the change adds no index, slice or division.
4. **One change:** a builder.md line: "before removing an `allow` or a suppression, build once with it off and list what it hid, then plan the cycle". It would have saved the second cycle.
5. **Issue:**
   - `broke I5`: the probe did not fail as written, since it depends on the kept runs. A plain `nikaia test` of 8 or more programs, then `--both-settings --filter NAME`, fails every time.
   - The suspected cause was right, and its settling check was useful.
   - `knowledge: CI and caches | A passing batched run is kept per setting and taken later, so one setting can be taken while the other is built alone.`
6. **Traps:**
   - `Fact: Core | Never pipe cargo clippy into head: it can end the run early and hide the exit code, so write to a file and print $?.`
   - `Fact: Lowering and lower-std | A program lowered as a batch module (as_a_module) has pub error sums, so rustc can warn there about items it accepts in the program built alone.`
7. **Next builder:**
   - `Fact: CI and caches | A batch's rustc messages are in /root/.cache/nikaia/test-places/<tag>/programs/batch-<setting>-<n>.said, beside .included and .modules (seen 2026-12-26).`
   - `Fact: CI and caches | A change to what a batch's crate allows must enter the kept runs' key, as project_batch_header() does in project_drive_test_keys, or old runs are still taken (4e4c3912, 2026-12-27).`
   - `Fact: CI and caches | 140 test programs at --both-settings took 1m34s, with the first fix built but not committed (run of #5625, 2026-12-26).`
