1. **Cost:** waiting on cold `packages/logic` `--locked` and plain builds (3-6 minutes each), plus a round of experiments spoiled because a leftover `target/` skipped the walk.
2. **Looked up:** how `ledgers.nika` copies and builds, the `--locked` paths in `proofs_answers.nika` and `project_write.nika`, and that `rod` lowers `logic` as a dependency and unions into its book.
3. **Checks:** the clean `--locked` builds at HEAD were useful; the full `ledgers --refresh` (6.5 minutes) and the builds run with `target/` present were wasted.
4. **One change:** `ledgers.nika -- --check` should print the `Error:` block, not the first 40 lines, which here were all warnings.
5. **Issue (QA input):**
   - `rules-gap`: the input did not say that the main session was already repairing the same ledger.
   - `knowledge: Prover | A --locked ledger check is reproducible by hand only with every target/ removed and a fresh NIKAIA_CACHE_DIR; otherwise no walk runs and it passes falsely.`
6. Traps:
   - `Fact: Prover | Before any hand --locked or ledger experiment, rm -rf the package's and rod's target/ and use a fresh NIKAIA_CACHE_DIR, or the result is meaningless.`
   - `Fact: Core | /usr/bin/time is missing and sh has no time keyword, so a script run with sh that starts a line with time fails with exit 127 and runs nothing.`
7. Work area:
   - `Fact: Ledger and bounds proofs | Files: scripts/ledgers.nika, crates/nikaia-compiler/src/proofs_answers.nika (proofs_trace_adopted), project_write.nika (project_write_proofs; a dependency build unions into the book).`
   - `Fact: Ledger and bounds proofs | At 0c889b07f (2026-12-22) a cold plain build of packages/logic left nikaia.proofs unchanged while --locked reported 7 unanswered questions; at fbd7a7d6c logic reported 3 and rod 2.`
   - `Fact: Ledger and bounds proofs | On 2026-12-22 a --refresh over the merged tree took 6.5 minutes (packages/logic 142 s, rod 28 s), at 0c889b07f.`
