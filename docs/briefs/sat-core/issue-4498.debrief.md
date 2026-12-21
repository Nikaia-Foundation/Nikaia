1. **What cost the most:** waiting on builds. There were three compiler cycles: the fix, then the two NK1261 warnings, then the `WALK_VERSION` raise. Two of them could have been avoided. About 3 turns also went on a stale `nikaia.derived` beside my probe: `check --bounds` showed the old verdicts while `lower` showed the new ones.
2. **What I looked up:** how a loop head forgets elements (`bounding_after_change`, `BoundsChanged.elements`, the `list|at|rest` place strings) and how D16 keeps a grown length (`bounding_by_frame`). I also looked up the `.bounds` expectation format and how to write a known test. The issue named the functions, which helped. I first misread a variant probe because sed took `[0]` as a character class.
3. **Checks:** the issue's probe on `$NIKAIA_OLD`, `--bounds-trace`, `nikaia test --known`, the `bounds` filter (60 tests), packages/logic (128), clippy and pre-push. Two were wasted: the first variant probes (the sed slip) and the first pre-push, which first showed both the warning and the walk-version failure, each needing its own cycle.
4. **One change:** builder.md should say that a `bounds_*.nika` change must raise `WALK_VERSION` in `bounds_proven.nika` and must add no NK1261 (write `String`, not `ref String`), both before the first cycle. That would have saved two cycles.
5. **What the issue lacked:**
   - complete for the cause: the traced functions were right.
   - knowledge: Lowering and lower-std | A change to any bounds walk file needs `WALK_VERSION` raised (x when kept walks may be wrong, y when the walk only proves more), or pre-push's `walk-version` check is red.
6. **Traps for the next builder:**
   - Fact: Probes | `check --bounds` on a scratch probe checked before a rebuild can show the old binary's verdicts from the `nikaia.derived` beside it; check a fresh copy of the file.
   - Fact: Core | Run `scripts/warnings.nika -- FILE` right after the first `lower-std`: a new `ref String` parameter is NK1261, which turns pre-push red and costs one more cycle.
7. **For the next builder in this area (bounds proofs):**
   - Fact: Ledger and bounds proofs | A method that only adds, called on an inner list `xs[k]`, is the change place `xs|+|` (`bounding_grown_inner`); `bounding_inner_floors` keeps `xs[f].len() >= old` (2026-12-21, 170d703a).
   - Fact: Ledger and bounds proofs | That fix made sv_sat's `propagate_clauses` 4 index checks fewer and sv_egraph's loops 3 fewer, counted from the lowered diff (2026-12-21, 170d703a).
   - Fact: Ledger and bounds proofs | `nikaia check --bounds --bounds-trace LINE F.nika` shows each goal on that line with the facts it was asked with; it is the fastest way to see which fact a change dropped.
