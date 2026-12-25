1. **Most cost:** finding who wrote logic's book. The issue pointed at run-to-run splits of book answers (`proofs_ask_as`), which turned out false. The real chain took many build/compare rounds: rod's consumer build lowers logic at `allow`, asks only a subset of questions, and rewrote logic's `nikaia.proofs` pruned to that subset. A stale warm lower-std cache also misled me for a while.
2. **Looked up:** the ADR-270 D23 wording (dependency books), the `allow`/`warn` gap (`bounds_report::unproved` asks extra questions at `warn`), where a member's book gets written (`project_drive` `writes` → `write_ledgers`), and that `lower-std --bounds` does not cover `packages/logic` (I used `nikaia check --bounds --bounds-trace` instead).
3. **Checks run:** history bisect of the book, a small dep/app repro, the test against the unfixed binary (failed as it should), the build cycle, a cold lower-std with an empty `NIKAIA_CACHE_DIR`, the logic→rod fixpoint, clippy, the `proofs::` and `project::` unit tests, and pre-push. **Wasted:** the warm lower-std after restoring the book (stale cache), and the `NIKAIA_FRESH_WALKS=1` rod run (walk cache ruled out).
4. **One change:** state in builder.md that only a cold lower-std (empty `NIKAIA_CACHE_DIR`) proves lowered output after a book change. The per-file cache does not see when an invariant's parts change.
5. **What the issue lacked:**
   - `wrong I7`: the suspected cause (book-answer split) was false. A consumer's build at `allow` pruned logic's book, and driver commit 516d17e94 committed that pruned book.
   - `broke I5`: it named commit e41abef4d, which does not exist.
   - `rules-gap`: it gave no history pointer to the commit that dropped the rule.
6. **Traps:**
   - Fact: Ledger and bounds proofs | A warm lower-std keeps a cached lowering when a rules invariant's parts change (`u PLACE` checks presence only), so verify book changes with an empty `NIKAIA_CACHE_DIR`.
   - Fact: Ledger and bounds proofs | `lower-std --bounds` does not cover `packages/logic`; use `nikaia check --bounds --bounds-trace` in the package.
7. **For the next builder in this area:**
   - Fact: Ledger and bounds proofs | A package's own build defaults to `unproved-checks = warn`; lowered as a dependency it runs at `allow` and asks fewer questions (logic: 64928 vs 62855 book lines, 2026-12-20, HEAD 171d1ce13).
   - Fact: Ledger and bounds proofs | Book writes for a non-entry member go through `project.rs` `lower_member` (`AS_DEPENDENCY`) and `proofs_book_read_held`; since ce1a0573 a consumer's build keeps what the book held.
   - Fact: Ledger and bounds proofs | Regenerate a package book whole with `nikaia build --search-unproved` in the package; logic's book is 65338 lines at ce1a0573 (2026-12-20).
