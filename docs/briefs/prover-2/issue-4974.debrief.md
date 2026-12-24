1. **Cost:** proving that the ~8000 dropped ledger lines were really stale and that the walk does no more work: four clean `lower-std` runs of 4-8 minutes, one ledger check, refresh and re-check, and a per-file `check --bounds` comparison that was killed.
2. **Looked up:** how to run a clean `lower-std` on a copy (`--sysroot COPY/crates`, fresh `NIKAIA_CACHE_DIR`), how to total `NIKAIA_WORK_LOG`, and the `.bounds` format.
3. **Checks:** the issue's test, `--filter bound` (190, before the new test existed), the f84fe8cd21 tests, the new test on both binaries, yaml, `--bounds` diff, fixpoint, ledgers, work gate, clippy, pre-push. Wasted: the first clean pair (timed under load, so repeated), the first ledger `--check` (its work log was not at `target/work.log`), the killed comparison, and `units::bounds` (matches 0 tests).
4. **One change:** `builder.md` should give one script for walk changes: clean old/new `lower-std`, summed walks/asks, verdict diff, then ledgers `--refresh` and `--check` with `NIKAIA_WORK_LOG=$PWD/target/work.log`.
5. **Issue:**
   - `wrong I7`: it looked for a lost fact about `q`/`pos`; the lost one was `data.len() <= 2^60`. Its suspected commit f84fe8cd21 was right.
   - `knowledge: Ledger and bounds proofs | A walk that proves more can remove thousands of nikaia.proofs entries, and a clean lower-std on a copy shows whether they are stale.`
6. **Traps:**
   - `Fact: Core | A wait loop on pgrep -f PATTERN matches its own command line and never ends; use tail --pid=PID -f /dev/null.`
   - `Fact: Core | nikaia run refuses a test program in tests/compiler/tests; use nikaia test --filter NAME, with --bless to record its output.`
7. **Next builder:**
   - `Fact: Ledger and bounds proofs | bounding_length_named(walk, name, false) in bounds_walk.nika drops the length's <= 2^60 for the whole body; state a relation with bounding_length_stated (2026-12-24, d6f9f70d).`
   - `Fact: Ledger and bounds proofs | Clean lower-std on a copy, NIKAIA_WORK_LOG summed: 231,531 walks and 381,598 asks with the change of d6f9f70d, 231,523 and 381,164 on 6e44457010 (2026-12-24).`
   - `Fact: Ledger and bounds proofs | lower-std --bounds: 7484 rows proved with the change of d6f9f70d, 7477 on 6e44457010; 3m48s real on 4 cores (2026-12-24).`
   - `Fact: Ledger and bounds proofs | check --bounds on one compiler file walks the whole package: migrate_views3.nika logged 1052 work lines, and three such files did not finish in 10 minutes (2026-12-24, before d6f9f70d was committed).`
