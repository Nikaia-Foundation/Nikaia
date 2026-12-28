1. **Cost:** waiting, not turns. There were four build cycles of 6 to 10 minutes. One was lost to a name clash (`viewed_parts`, NK1148) and one to `(ref inner, true)`, which rustc refused in the lowered file. The test sweep and the Rust tests took about 30 more minutes. Reading how each pass treats a struct literal took the most tokens.
2. **Looked up:** which passes know a struct's view fields (`keeps.nika`, `buffers.nika` in three places, `view_changes.nika`, `emit_core_args.nika`, `emit_item.nika`), how `lent_fields` and `lent_reads` differ, and that #5210 and #5261 are the same area.
3. **Checks:** probe matrix, `lower-std` fixpoint, `test --known`, 18 filters at both settings, Rust `it` tests, clippy, unproved, warnings, pre-push. Wasted: clippy and warnings ran twice and the Rust tests twice, because my `head`/`grep` cut off the results; many filters overlapped (`view`, `field`, `lent`, `handed`).
4. **One change:** have `builder.md` say to grep a new function's name across `crates/nikaia-compiler/src/*.nika` before the first `lower-std`.
5. **Issue lacked:**
   - `broke I7`: the cause named only the checker; `keeps.nika`, `buffers.nika`, `view_changes.nika` and the emitter lacked the variant too, and the other forms were not run.
   - `broke I5`: the probe mixed in a second defect, a `match` in `println` with a number an arm binds, which fails without any view.
   - `rules-gap`: *Possibly the same* missed #5210 and #5261, which this fix also closes.
6. **Traps:**
   - Fact: Lowering and lower-std | All files of `crates/nikaia-compiler/src` share one namespace, so grep a new function's name there before `lower-std`, or NK1148 costs a cycle.
   - Fact: Lowering and lower-std | `lent_fields` makes the argument or field emitter write the `&`, `lent_reads` makes `emit_expr` write it inside a `Some(` wrap; a node emitted under both gets `&&`.
   - Fact: Probes | Probe an enum's part with a helper function that matches on it, not `println(match ..)`, so a defect of the `match` does not hide the one you test.
7. **Same work area:**
   - Fact: Views and lending | A rule for a struct's `ref` field has a variant twin in `check_core_call_part_lent`, `keeps_a_view_part`, `viewed_variant_parts`, `untethered_variant` and `vc_builds_a_variant`; change both (993d818b, 2026-12-26).
   - Fact: Views and lending | `nikaia test --both-settings --project tests/compiler --filter view` ran 526 programs, 0 failed (2026-12-26, tree of 993d818b).
