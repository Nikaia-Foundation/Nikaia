**(1) Cost:** mostly waiting on the `lower-std`/build cycle and the unproved check (one `check --unproved-checks=error` took 3m18s), then tracing the second red step (the `check.drive` digest) that the input did not show.

**(2) Lookups:** which steps the short checks run after the unproved one (`scripts/drive.nika` around line 2135); that `perfgate.nika --digests` writes its output to `target/perfgate/out/`; that `HEAD` was behind `origin/develop`.

**(3) Checks:** used were unproved `--check`, `lower-std`, the filtered `tests/compiler` run (51 passed), pre-push and `perfgate --digests`. Wasted: listing the grammar and clone test names, and one commit dry run on a scratchpad report, which was refused as `Outside`.

**(4) One change:** `qa-input.txt` should list the short-check steps that did not run after the first red one, so QA runs the cheap ones too.

**(5) The brief lacked:**
- `rules-gap`: the input named the red step but not that later steps were unrun, and `perfgate --digests` was also red.
- `knowledge: Scripts | a compile-row digest mismatch is settled by running the row's command on the pre-change source and checking it reproduces the recorded digest.`

**(6)**
Fact: Core | A short-check run stops at its first red step, so after fixing it run the later cheap ones (`scripts/perfgate.nika -- --digests`, about 8 s) before reporting (2026-12-23, fixed in 8c7b5ba2).
Fact: Scripts | A change to `scripts/drive.nika` changes the output of the `check.drive` row, so record its digest in `benches/perf.baseline` in the same commit (3bf191f08 did not).
Fact: Scripts | `commit.nika` refuses a report path in the scratchpad (`Error: Outside`), so write step reports beside the final report.

**(7)**
Fact: Ledger and bounds proofs | `nikaia run scripts/unproved.nika -- --check` judges the three `within = "std"` packages, and `nikaia check crates/nikaia-compiler/src/assets.nika --unproved-checks=error` lists the compiler's sites (3m18s, 2026-12-23, at 937fffe6e).
Fact: Ledger and bounds proofs | A counter started at a `len()` and stepped in only one branch is not proved below zero-safe by `while each < xs.len()`; adding `each >= 0 &&` proves it (compiler index 1006 to 1004, 2026-12-23, 3df91a78).
