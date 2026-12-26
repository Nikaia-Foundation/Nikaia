1. **Cost:** waiting on two wide `nikaia test` runs, about 25 minutes for 2,228 programs and up to 20 for the final checks. Next came the `ref Walk` shape: two debug builds to learn that an older mechanism, `carries_input`, already spelled that parameter. A botched `fmt` merge of `views.nika` cost about three turns.
2. **Looked up:** ADR-tether-v1 D27 (the rule for this case, read late), the ledger column `FnContract.stores` and its five readers, and the reach marks `+ ^ ! ~` in `views.nika`.
3. **Checks:** probe matrix on old and new binary, `tests/compiler` filters, `--std`, `it` views, clippy, pre-push, fixpoint. The first filter run found a real regression (a kept `Bytes` cut was copied). Partly wasted: the 2,228 run, as I changed the rule for generic structs afterwards and repeated only 1,155.
4. **One change:** have `builder.md` say to format a scratch copy of a pre-#2976 file and never the file itself; Core's `git add -p` advice is refused by the same section.
5. **Issue lacked:**
   - `broke I6`: the expected result was "print 2 or be refused"; ADR-tether-v1 D27 decides it (one lifetime, so print 2).
   - `knowledge: Lowering and lower-std | What a function keeps in a mut parameter's place is FnContract.stores, written by places_of in views.nika.`
6. **Traps:**
   - Fact: Lowering and lower-std | `rsrc_type_holds_view` is true for `Bytes`, so a rule meant for structs of views asks `unit.borrowing` instead.
   - Fact: Lowering and lower-std | A `ref T` parameter stored into another parameter's field is also in `carries_input`, which skips its `stores` entry in `emit_function.nika`.
   - Fact: Probes | `nikaia run` waits silently on the build lock while a `nikaia test` run builds; `nikaia check` still answers at once.
7. **Next builder:**
   - Fact: Views stored in parameters | `stores` holds `v:s` (a view of `s` is kept) or `v:*s` (only what the views in `s` point into), read by `views.nika`, `buffers.nika`, `view_changes.nika` and `emit_function.nika` through `store_source` (2026-12-25, 703f9999ea).
   - Fact: Views stored in parameters | `nikaia test --project tests/compiler --filter stor --filter lent --filter struct --filter view --filter keep --filter bytes` covers the area; with `--filter kept` and `--both-settings` it was 1,155 tests, all passing (2026-12-25, final tree of 63cbc85374).
