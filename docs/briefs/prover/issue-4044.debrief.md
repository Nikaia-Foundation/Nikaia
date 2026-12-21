1. **Most time:** finding out whether items 1 and 3–5 could be built at all. The `ready` label and "items 3–5 are next" pointed one way; the supervisor's comment after run 2 and run 2's I7 correction pointed the other. I had to read `bounds.rs`, `panics.rs`, `bounds_proven.nika` and the reports of runs 2 and 8 to settle it (about 12 turns).
2. **Looked up that the brief could have given me:** that #4041 (D1, under D1a) is closed and how; that #4427's fix is already in HEAD on queue/prover; that ADR-prover-graph-v1 D1a sets compiled ports aside; and that run 2's report gave item 1 a `wrong I7`.
3. **Checks:** the binary-vs-HEAD check, `where.nika`, a few `sed` reads and the disk figures. None were wasted, but all of them only showed again what the earlier run had already found.
4. **One change:** the driver should not set an issue `ready` while a supervisor comment says items wait on another build ("waits for D1/D5") and no issue is named for that build. Asking for a `Needs #N` on every "waits for" in comments would have ended this run in turn 2.
5. **What the issue lacked:**
   - `wrong I7`: item 1 says the worklist's settled state holds site answers, but it asks no site goal.
   - `broke I3`: the issue went `ready` while items 1 and 3–5 wait on a D1/D5 build that no issue holds.
   - `broke I5`: there is no rule for which walk's goals count as settled under D4's candidates.
   - `rules-gap`: no rule makes a supervisor comment that splits an issue name the dependency as `#N`.
6. Fact: Core | A supervisor comment that says items "wait for D1/D5" blocks those items even after the label goes back to `ready`; check that the work it waits on is closed before planning.
7. Facts for the work area:
   - Fact: Ledger and bounds proofs | The per-site walk is `bp_walk_adopted` (`bounds_proven.nika` 1305): a book-alone walk, then a searching one if the book holds no trace. The check report (`proven_kept_or_walked`) and the lowering (`proven_taken`) already reuse `proven_for_lowering`'s answer (read 2026-12-21, a62cc7f33).
   - Fact: Ledger and bounds proofs | `bounds_found` (`bounds_returns` at `bounds_walk.nika` 17992, plus `bounds_fields`) asks no site goal. Only free functions that return a whole number or a list, and writer bodies, are walked there (a62cc7f33).
