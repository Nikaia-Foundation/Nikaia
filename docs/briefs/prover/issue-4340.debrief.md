1. **What cost the most.** About 30 turns went on the hypothesis that `rules_settle` re-searching the rules unseeded in a traced body was the cause. I then built a fix with a ~15-minute re-proving `lower-std` before checking whether *any* trace line flips the verdict. That one-probe check (`--bounds-trace 1`) came last, and it showed the cause lies elsewhere. Building a small reproducer program cost another ~10 turns for nothing.
2. **What I looked up.** I had to find three things myself:
   - The ADR-369 D4 amendment on seeded searches.
   - `report_checked`'s split between kept proof and fresh walk (bounds_report.rs:161-200).
   - The fact that `target/fast/nikaia` predated d63e6bd93.
3. **Checks run, and which were wasted.**
   - Useful: book versus no book on a git-archive copy of packages/logic, `NIKAIA_FRESH_WALKS=1`, `--search-unproved`, and the shape (2) check on maps.nika.
   - Wasted: the h/ and h2/ heap/place probes, the fix cycle and the revert cycle (about 30 min of builds).
   - A slip in my own report: I said the 231-vs-235 run used a "rebuilt book". It actually ran on the scratch copy's current book (`book.cur`), because a relative `cp` failed. The figures are as printed, but which book it was is not certain.
4. **One change that would have saved the most.** In builder.md: "a trace-dependent verdict: first run the trace on a line outside every body; if that flips the verdict, the cause is in the report's path, not the walk."
5. **What the issue lacked.**
   - `wrong I7 | the suspected worklist state was not the cause; any trace line takes report_checked's fresh-walk path`.
   - `broke I5 | shape (2) was probed on a tree from before d63e6bd93 was committed and does not reproduce at HEAD`.
   - `rules-gap | the issue did not say whether the package's committed nikaia.proofs is a fixpoint of HEAD's compiler`.
6. **Traps the next builder will meet.**
   - `Fact: Core | target/fast/nikaia can predate HEAD; probe with target/bins/<HEAD sha12>/nikaia, or build first.`
   - `Fact: Ledger and bounds proofs | a non-empty --bounds-trace makes report_checked walk afresh (proven_traced) instead of taking the kept proof, so the verdicts can differ from a plain run when a book is open.`
   - `Fact: Core | target/bins/acd7bf721217/nikaia's fmt rewrites 665 lines of committed bounds_rules.nika; apply edits to the git show HEAD text and do not fmt with that binary.`
7. **What the next builder in this area needs first.**
   - `Fact: Ledger and bounds proofs | packages/logic/nikaia.proofs at acd7bf721 is no fixpoint: a build from it rewrites it, and check then gives 235 sv_simplex proofs instead of 229 (2026-12-20, acd7bf721).`
   - `Fact: Ledger and bounds proofs | measure on a git-archive copy of packages/logic: nikaia check --bounds src/main.nika, with and without --bounds-trace 1, with the copy's own book: 235 vs 231 proved, 1670 rb_has lost (2026-12-20, acd7bf721).`
