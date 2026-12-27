1. **Most cost:** timing the opened phase. I built three instrumented binaries to split `rules_settle`, cache hits and BOOK_ALONE vs SEARCH, at about 150 s per cold measurement. Only after that did I check whether the committed book was current, and it was not: that alone explained the 76 s.
2. **Looked up:**
   - the call chain `bp_pre_walks` → `bounds_fields`/`bounds_returns` → `rules_settle` → `rules_holding` → `rules_check_once`;
   - the phase names and the BP_* constants;
   - the fact that `proofs_trace_adopted` falls back to SEARCH on a stale book;
   - the fact that the driver's `drive_ledgers` refreshes books.

   The brief could have named all four.
3. **Checks run:**
   - cold measurements: committed book, no book, refreshed book;
   - `build --locked` on a copy (it showed the book lacks 275 entries);
   - an unlocked refresh, and a clean rebuild.

   Wasted: the rt2 and rt3 cache traces (about 40 % of the time). Running `build --locked` first would have settled the question.
4. **One change:** a brief that measures "with the committed book" should first run `nikaia run scripts/ledgers.nika -- --check --tree HEAD` and stop if the book is out of date.
5. **What the issue lacked:**
   - `wrong I7`: it says rules are "settled again although inputs did not change", but the per-check cache already hits across rounds (opened-found: 7134 hits, 3645 misses). The cost was a book-alone run that was not adopted, then a full search.
   - `rules-gap`: no rule asks an issue that quotes a figure measured with a committed ledger to say whether that ledger was current when measured.
6. Fact: Ledger and bounds proofs | An out-of-date `nikaia.proofs` makes `bp_pre_walks` run BP_BOOK_ALONE and then BP_SEARCH, roughly doubling the opened phase; check with `build --locked` on a copy before you trust any `--bounds` timing.
   Fact: Measuring | Under NIKAIA_NO_CACHE=1, warm and cold runs differ only by the book; a figure "with the committed book" is meaningless unless `ledgers.nika -- --check` passes at that commit.
7. Fact: Ledger and bounds proofs | Key files: `bounds_proven.nika` `bp_pre_walks` (~1195), `bounds_rules.nika` `rules_settle` (2822) and `rules_check_once` (~3800), `proofs_answers.nika` `proofs_trace_adopted` (635).
   Fact: Ledger and bounds proofs | Measure: in a logic copy, `NIKAIA_SYSROOT=crates NIKAIA_NO_CACHE=1 XDG_CACHE_HOME=<empty> nikaia check --bounds src/sv_simplex.nika`.
   Fact: Ledger and bounds proofs | 2026-12-20, 179c5dae9, logic sv_simplex cold: committed (out-of-date) book 146.5 s wall, opened rules_settle 76.0 s; refreshed book 55.0 s wall, opened rules_settle 1.7 s; no book 191.2 s.
