1. **Most cost:** finding why `ledgers --check` was red. The log cut `--locked`'s reason off after 40 lines of warnings, and each clean `packages/logic` build took 3–5 minutes over several rounds of temporary prints.
2. **Looked up:** the lookup path for proofs entries (`proofs_answers.nika`, the worker merge in `crates/nikaia/src/proofs.rs`), ADR-prover-graph-v1 D5a and D6, and the short-check order in `drive_watch_tests`.
3. **Checks:** `ledgers --check`, proofs tests, clippy, pre-push, work gate, unproved and digests were run. Wasted: the trace and trail dumps before printing the failed replay itself, and a first regression test with one source file, which never reached a worker.
4. **One change:** `ledgers.nika` should print the `Error:` line first, ahead of the build's warnings.
5. `rules-gap`: `qa-input.txt` did not say which short-check steps had never run.
   `knowledge: Core | A --locked ledger failure's reason is the last Error: block, which ledgers.nika's 40-line head cuts off; run nikaia build --locked in a copy of the directory.`
6. `Fact: Core | tests/compiler .stdout tests that print compiler help are not covered by pre-push's expectations step, so grep them after rewording a message.`
   `Fact: Core | A .nika fix changes nothing until lower-std has run, so a fails-before run taken before it proves nothing either way.`
   `Fact: Core | A test that needs a nikaia.proofs entry needs a check the cheap tier cannot decide, such as twelve ±1 numbers never summing to 1.`
7. `Fact: Ledger and bounds proofs | A worker's entries reach the book through proofs_book_found and proofs_book_merge (proofs_answers.nika), which lower-std's parallel file lowering uses, so a regression test needs two source files (d783dc60d, 2026-12-23).`
   `Fact: Ledger and bounds proofs | A proved st: log stops replaying when the CNF encoding changes; print sv_check_trimmed's reason in sv_trimmed_verified to see why (d783dc60d, 2026-12-23).`
   `Fact: Ledger and bounds proofs | Work gate over ledgers --check, walks/baseline: sv_sat 8504/5201, sv_check 6018/2450, sv_strategy 4998/3406 (tree of d783dc60d, 2026-12-23).`
