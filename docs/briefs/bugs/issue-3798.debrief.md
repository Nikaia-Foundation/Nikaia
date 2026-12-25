1. **Most time:** about seven full cycles (`lower-std`, build, `lower-std`, tests), 7 to 19 minutes each. Three were redone for faults a probe could have shown first: a false tie on number maps, one on counted `Bytes`, and a watch that matched methods by name only.
2. **Lookups:** the readers of `FnContract.stores` (views, view_changes, buffers, keeps, emit_function), that `method_callees` holds the resolved callee, and ADR-views-v5 D32's text.
3. **Checks:** probe matrix on old and new binary, known defects, 11 test filters, clippy, fixpoint, callgrind, pre-push. Wasted: the first cycle (killed after I edited under it), two callgrind comparisons with a cold cache or a run too long, and one full pre-push that was red on a needless `.clone()`.
4. **One change:** builder.md should say to run `scripts/warnings.nika` on the changed `.nika` files right after the first `lower-std`, and to probe false ties (numbers, `Bytes`, copies) before the first build of any lifetime or `stores` change.
5. **Issue:**
   - `wrong I7`: the suspected `hb_stored_fields` was not the cause; `places_of` and `rsrc_method` in views.nika were.
   - `broke I7`: the cause was not run in its other forms; a free function, an own method and `ref Node` failed alike.
   - `knowledge: Lowering and lower-std | A parameter shares a lifetime with a mut place only if the ledger's stores (places_of, views.nika) names it; the emitter only reads that.`
6. **Traps:**
   - Fact: Lowering and lower-std | A change to `stores` has five readers (emit_function, keeps, buffers, view_changes, views), and naming a plain `Bytes` there makes the lowering copy it instead of counting its owner.
   - Fact: Probes | A method rule that matches by name can pass alone and fail in `tests/compiler`, whose `src/` declares its own `put`; use `facts.method_callees`, keyed by the receiver's node.
   - Fact: Core | `nikaia check` in `packages/logic/rod` leaves an untracked `target/` there, which `git add` of the status list then stages.
   - Fact: Core | Do not edit compiler `.nika` files while a `lower-std` cycle runs; its two runs then read different sources.
7. **Next builder:**
   - Fact: Views and stores | Key files: views.nika (`places_of`, `rsrc_method_stores`), buffers.nika (`stored_method_arguments`), view_changes.nika (`vc_kept_by_method`), text_tiers.nika (`hb_text_field_roots`).
   - Fact: Views and stores | `valgrind --tool=callgrind nikaia check examples/1brc.nika`, second run on: 254.9M instructions before 258375e0, 255.4M after (2026-12-23); a first run after a build read 476.6M.
