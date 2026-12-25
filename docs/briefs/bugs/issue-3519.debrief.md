1. **Most time:** tracing how the checker tracks untyped numbers (about 12 turns of reading `check_core_method`, `check_numbers4` and `check_core_stmt`). The `lower-std`/build cycle took the most wall-clock time, but it ran only once.
2. **Looked up:** where untyped number lists are tracked (`open_items_of`, `open_list_of`, `open_walks`, `open_elements` in `check_numbers4.nika`), and that `.copied()` is decided by the checker's `copied_walks`, not by the emitter. ADR-285 D34 is the rule. The brief pointed at `emit_core_calls.nika`, which was the wrong place.
3. **Checks:**
   - Useful: the issue's probe, neighbour probes (`.iter()`, a list literal, the `let` form) lowered and read in `.rs`, the fails-before run on `$NIKAIA_OLD`, the new test in both settings, the `open`/`collect`/`par` filters, clippy, the `lower-std` fixpoint and pre-push.
   - Wasted: the `--filter par` run (537 tests) was more than the change needed.
4. **Change that saves most:** builder.md: "for an NK1343 at a walk, lower the probe and its neighbours (a literal list, a typed list, `.iter()`) first, then compare where `.copied()` appears". That separated checker from emitter in two turns.
5. **What the issue lacked:**
   - wrong I7: the suspected cause (`par_iter` emission in `emit_core_calls.nika`) was false. The checker lost the untyped number at `collect()`, and plain `.iter()` failed too.
   - wrong I5: the expected 4999950000 is wrong for `0..100000`, which includes 100000; the right sum is 5000050000.
6. **Facts for the next builder:**
   - Fact: Probes | Nikaia's `a..b` includes `b`, so an expected sum copied from an issue must be recomputed before it goes into a `.stdout`.
   - Fact: Lowering and lower-std | A missing `.copied()` on a walk of numbers is decided in the checker (`copied_walks`, set from `open_walks`/`open_items_of` in `check_numbers4.nika` and `check_core_method.nika`), not by the emitter.
   - Fact: Core | `nikaia fmt` on a compiler `.nika` can still re-indent blocks you did not touch (`check_numbers4.nika`, 2026-12-18), so check the diff after fmt.
7. Fact: none
