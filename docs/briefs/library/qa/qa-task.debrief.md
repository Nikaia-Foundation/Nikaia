1. **Most time:** waiting on builds. The `check --unproved-checks=error` listing took 2 minutes, the `lower-std`/build cycle with the ratchet about 20, and the tests with clippy a few more. Turns were few.
2. **Looked up:** whether a red step stops the later short checks (`drive_watch_tests` in `scripts/drive.nika`: it does not). The brief could have said so.
3. **Checks:** `unproved.nika --check`, the four test filters, `fmt`, clippy and `pre-push` all served. The extra build before the tests may have been redundant, since I never confirmed whether the second `lower-std` changed anything.
4. **One change:** have `qa-input.txt` list each unproved site's `file:line` new since the ledger, not only the per-file count. The builder would then skip the listing and picking out 2 new sites among 17.
5. **Issue lacked:**
   - The new sites (`into[0]`, `into[1]`) and the culprit commit 6be577d42c: `rules-gap`.
6. **Traps:**
   - `Fact: Ledger and bounds proofs | A length check on args does not carry to into = args.clone(), so guard into.len() where the clone is indexed (9f4b631f, 2026-12-24).`
   - `Fact: Core | nikaia fmt on check_core_args.nika re-indents unrelated if blocks (#4100); rebuild the file from HEAD plus your hunk (2026-12-24, 9f4b631f).`
7. **Work area:**
   - `Fact: Ledger and bounds proofs | nikaia check crates/nikaia-compiler/src/assets.nika --unproved-checks=error lists every unproved site in about 2 minutes (2026-12-24, 9f4b631f).`
   - `Fact: Ledger and bounds proofs | scripts/unproved.nika -- --check after 9f4b631f: compiler index 985, overflow 1001, division 3, with "fell" reported and the ledger not rewritten (2026-12-24).`
