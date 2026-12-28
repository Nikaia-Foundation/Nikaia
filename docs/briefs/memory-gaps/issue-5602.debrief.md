1. **Cost:** waiting, not thinking. There were five `lower-std` and build cycles (about 15 min each, one lost to the clash of `handed_back` with `views.nika`), `--filter keep` runs of 5 to 15 min, and over 10 min for `scripts/warnings.nika`. The `keep` failure on `many_lists_…` cost most of the last third. I also first misread four old-compiler failures as the same flake; they were my own new test files.
2. **Looked up:** ADR-312 D1 (a handle is duplicated on handover, no `.clone()`); that `--sharing` belongs to `check`/`build`, since `explain` waits on stdin; how test batches are built (`project_batch.nika`); where per-package facts are kept (`OnceTables` in `modules.rs`).
3. **Checks:** probes on old and new binary, filters shared/keep/task/async/lock, `it` tests, clippy, warnings, pre-push, fixpoint. Wasted: the separate `warnings.nika` runs (pre-push does it again), one pre-push cut off by my timeout, and the old-binary `keep` run in the real tree, which my new `src/` files broke.
4. **One change:** say in builder.md that pre-push already runs the warnings census, so it is not run separately, and that pre-push needs `run_in_background`.
5. **Issue lacked:**
   - `rules-gap`: the single-file form (`let m = fresh()` into a task) fails with the same NK1343 from a second cause.
   - `rules-gap`: *To build* asks for a known-defect probe, but a two-file defect cannot be one without breaking the whole test package.
   - `knowledge: Lowering | Sharing counts are chosen per file; what a package's files must agree on goes through PackageSharing in modules.rs (3bd4b2c4c1).`
6. **Traps:**
   - `Fact: Core | All files of a package share their names, so grep crates/nikaia-compiler/src for a new helper's name before a cycle (NK1148).`
   - `Fact: Core | A file in tests/compiler/src that the old compiler cannot build fails every test there that links the package; compare old and new on a git archive copy of tests/compiler.`
   - `Fact: Core | nikaia explain reads stdin and hangs without </dev/null; the sharing report is nikaia check --sharing FILE.`
7. **Same area:**
   - `Fact: Sharing counts | Key files: sharing.nika (sharing_outside, result_slot), ledger_columns.nika (sharing_outside_of), modules.rs (PackageSharing).`
   - `Fact: Sharing counts | Check with nikaia test --both-settings --project tests/compiler --filter shared (46 passed, 2026-12-26, tree of 8d5cdaca78) and cargo test --profile fast -p nikaia --test it -- sharing:: word_locks::.`
   - `Fact: Sharing counts | A build where nothing crosses a thread is probed with artifact = "c-library" and target = "wasm32-unknown" under [build]; there the keeps decide the count.`
