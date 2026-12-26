1. **Most cost:** waiting on three cold `lower-std` cycles that re-proved std, about 10 minutes each. The second cycle was for the census-row dedupe fix, and the third for the `WALK_VERSION` raise that pre-push asked for late. Before the summary, keeping my hunks clean after `nikaia fmt` rewrote whole files also cost turns.
2. **Looked up:** the `--bounds-trace` row format and how rows are deduplicated by text, the pattern of the existing `bounds_trace_*` tests, how a `nikaia run` tool reads files (`fs::Root`, `cli::args()[0]`), and the `WALK_VERSION` x/y rule in `bounds_proven.nika`.
3. **Checks run:** the build cycles, the new tests (`--bless`, then `--both-settings`), the same tests on the old binary (both failed, as they should), the five `bounds_trace_*` tests, `ledgers --check`, pre-push twice, and `--lib bounds`.
   - Wasted: `--lib bounds`, which ran 0 tests, and the first pre-push, whose only use was to turn up `walk-version`.
4. **Change that would have saved the most:** the brief should say "a change to a walk file raises `WALK_VERSION` in `bounds_proven.nika` (y if it proves the same)". That would have saved a whole re-proving cycle.
5. **What the issue lacked:**
   - `knowledge: Ledger and bounds proofs | trace rows are deduplicated by their text in bounding_trace_row, so a per-goal row must be joined to its goal's row.`
   - `knowledge: Ledger and bounds proofs | any edit to a bounds_*.nika rewrites nikaia.proofs entries for its own goals; that is expected and does not mean the questions changed.`
   - `rules-gap`: the issue did not say how to run a package census file by file (`check --bounds --bounds-trace F.nika:all src/main.nika` from the package directory).
6. **Traps the next builder will meet:**
   - Fact: Ledger and bounds proofs | pre-push `walk-version` goes red when any `bounds_*.nika` changes and `WALK_VERSION` in `bounds_proven.nika` was not raised; raise it before the first build cycle.
   - Fact: Lowering | `nikaia fmt` reformats `bounds_walk.nika` and `bounds_rules.nika` whole; fmt a HEAD copy and apply only the diff of your own hunks.
   - Fact: Syntax gaps | in a `nikaia run` tool `cli::args()[0]` is the binary, and a report path must be relative below the cwd under `fs::Root::Dir(".")`.
7. **For the next builder in this area:**
   - Fact: Ledger and bounds proofs | `tools/bounds-census.nika -- REPORT...` sums saved `--bounds-trace all` reports.
   - Fact: Ledger and bounds proofs | for a package, run `check --bounds --bounds-trace F.nika:all src/main.nika` once per file; for a compiler file, `lower-std --bounds --bounds-trace NAME.nika:all`.
   - Fact: Ledger and bounds proofs | packages/logic census (2026-12-18, 39258294): proved 1272, of which 607 were not by the facts alone, 222 difference and 202 with `||`/`!=`; open 800, of which 405 have every name known and 218 have a length unknown. Running it took about 15 minutes.
   - Fact: Ledger and bounds proofs | bounds_walk.nika census (2026-12-18, 39258294): proved 343, of which 191 by difference and 115 by interval; open 193, of which 60 have every name known and 58 have a length unknown.
