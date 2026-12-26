1. **Most turns:** tracing the cause from `nothing_borrowed` back through `emit_fn_borrows`, `rsrc_seed`/`buffered`, `package_borrowing_types` and the ledger `tethered`, then into `declare_items`. About 15 turns. What settled it: a one-file and a two-file probe package, with their `nikaia.contracts` compared side by side.
2. **Looked up:** that `FnContract.borrows` is filled from the written `returns` (so empty means "nothing found", never null), and where a type's `tethered` is computed (`ledger_items.nika` `declare_items`). Neither ADRs nor syntax were needed.
3. **Checks run:** the cycle (lower-std, build, lower-std, fixpoint on the first try); both probe packages; the new test in both settings and on `$NIKAIA_OLD`; `tests/language`; the three filters; pre-push. None was wasted.
4. **Change that would have saved most:** a builder-facts line saying to compare the generated `nikaia.contracts` of a one-file and a two-file twin first for any "across files" view defect. That shows a missing `tethered` or `returns` in one turn.
5. **What the issue lacked:**
   - `wrong I7`: the cause, though unmarked, was stated as "the inference misses a view through a variant's constructor". The walk handles the variant. The function was never walked, because the ledger had no `tethered` for a struct whose field type comes from another file.
   - `broke I7`: the cause was not marked `suspected` and named no check that would settle it.
6. **Traps:**
   - Fact: Probes | For a view defect across files, run a one-file twin and a two-file twin of the package and diff their `nikaia.contracts` (`tethered`, `returns`) before reading the emitter.
   - Fact: Core | `nikaia test` in `tests/language` rewrites `tests/language/nikaia.lock`; leave it out of the commit.
7. **Work area (Ledger):**
   - Fact: Ledger and bounds proofs | A type's `tethered` is written in `ledger_items.nika` `declare_items` (`tethered_fields`, `declared_enum`); since 5d52e0e9 (2026-12-02) it is checked against the union of every file's `borrowing[u]`, and the result-source walk (`views.nika` `package_borrowing_types`) reads it.
   - Fact: Ledger and bounds proofs | `FnContract.borrows` is never null for a function that has a contract; `[]` means no source was found or the function was not walked (`buffered` false), so `emit_function`'s `has_borrows` is true for every function with a contract.
