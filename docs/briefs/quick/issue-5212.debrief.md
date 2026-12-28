1. **Cost:** six build cycles of about 5 minutes each. Three of them went on `keeps.nika`, which I only reached after the first build: `return o ?? b`, then a false refusal of std's `MapTable::slot`, then `let q = o ?? b; return q`. Reading the `??` code across eight compiler files came second.
2. **Looked up:** ADR-279 D5, D7 and D10 (when `??` lends or takes), ADR-views-v5 D5, how a pending `??` is lent (`a_pending_coalesce_is_lent`), and the #5055 commit, which was the template for this fix.
3. **Checks:** probes, `lower-std`, 12 test filters, 531 Rust tests, unproved, clippy, and pre-push twice. The first pre-push was partly wasted because one expectation still needed recording. Several filters overlapped with its `expectations` step. A `fmt` glob also rewrote ten existing tests, which I restored.
4. **Brief change:** tell the builder to probe each shape with locals, with parameters read again by the caller, and with a returned value before the first build. That would have shown the `keeps.nika` work up front and saved about three cycles.
5. **Issue lacked:**
   - `broke I7`: the suspected cause named only the checker and the lowering, but the keep marks (`keeps.nika`), the caller's keep (`buffers.nika`) and the walk of changes (`view_changes.nika`) needed the same rule.
   - `broke I6`: it cites ADR-views-v5 D5 but not ADR-279 D5/D7, which decide when `??` lends.
   - `knowledge: Lowering and lower-std | A call's argument already lends a `??` through `pending_coalesces` and `lent_coalesces`, so a new lending position asks `a_pending_coalesce_is_lent` instead of writing its own lowering.`
6. **Traps:**
   - `Fact: Lowering and lower-std | A new form lent into a view field needs five places: `lent_choice_viewed`, `vc_lent_ways`, `keep_field_value` with `keeps_lent_ways`, `untethered_lent`, and the emitter.`
   - `Fact: Lowering and lower-std | A rule in `keeps.nika` that keeps a parameter must leave out types that copy (`TypeContract.copies`), or std functions such as `MapTable::slot` are refused with NK2302.`
   - `Fact: Core | `nikaia test --bless` writes a `.stderr` only if the file exists, so create it empty first.`
   - `Fact: Core | Never run `nikaia fmt` on a glob in `tests/compiler/tests/`: it rewrites existing tests that are not in `fmt` form.`
7. `Fact: none`
