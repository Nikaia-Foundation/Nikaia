1. **Biggest cost:** waiting for the slow checks. `unproved --check` ran past the 10-minute foreground limit, `pre-push` with compiler sources staged ran in the background, and the first check listing took 2 minutes for 22,755 lines. The session also ended during the first build call.
2. **Looked up:** how `scripts/unproved.nika` decides red (only package totals; the per-file list is informational), and which of the 19 refusals in `check_core_args.nika` was new.
3. **Checks:** build, `lower-std` to fixpoint, fmt, clippy, `unproved --check`, one test filter and `pre-push` all served. I did not run the other two new tests from `f5d6d44585`; `pre-push`'s `expectations` covers only `.stderr`/`.stops` tests.
4. **Best change:** the QA input should name the new refusal sites, meaning the difference against the ledger, instead of only the per-file counts.
5. **What the input lacked:**
   - `rules-gap`: no file:line of the new unproved index, only the counts.
   - `knowledge: Ledger and bounds proofs | unproved --check is red only when a package total grows; files listed under "grew" with a kind whose total did not grow fail nothing.`
6. Trap:
   - `Fact: Core | A new expected[at] in a compiler .nika needs an at < expected.len() guard, or the unproved ledger's short check turns red, which the builder's cheap checks do not run.`
7. Work area (Ledger and bounds proofs):
   - `Fact: Ledger and bounds proofs | Measure with target/fast/nikaia run scripts/unproved.nika -- --check (over 8 min for the three packages, so run it in the background); 2026-12-26, commit 980dabb6: compiler src index 968 (ledger 969), overflow 958 (ledger 959), division 3.`
   - `Fact: Ledger and bounds proofs | nikaia check crates/nikaia-compiler/src/assets.nika --unproved-checks=error lists every site of the compiler package (about 2 min, 2026-12-26, f5d6d44585); filter the output by file name.`
