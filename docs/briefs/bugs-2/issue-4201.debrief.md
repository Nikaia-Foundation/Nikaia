1. **Cost:** the five `lower-std` + build cycles, about 5-6 minutes each. Two of them came after probes showed that the corrected type reached rustc through further positions (`let`, result, map read). One cycle was lost to my own parse error (`match value ?? return false {`). Pre-push `expectations` (1094 tests) ran past the 600 s foreground limit.
2. **Looked up:** `written_ty` in `declared.nika`, `pointed_at` in `ty.nika`, ADR-c-boundary-v2 D14/D15, and the #1666 precedent (`text_option_results`).
3. **Checks:** ran the known-defect move, fails-before, `tests/compiler` filters, `it` filters, clippy, pre-push and the fixpoint. Wasted: the `nikaia-compiler --lib` run (0 tests), a second run of the `view` and `list` filters because my `head` cut off their result lines, and probes run on a stale binary after a failed `lower-std`.
4. **Change:** builder.md's cycle should stop when the first `lower-std` refuses, instead of building and probing the old binary.
5. **Issue lacked:**
   - `wrong I7`: `check_core_comptime_arrives` was not the cause; `written_ty` put the `?` on the element.
   - `broke I7`: the other forms (parameter, result, `let`, field) were not probed, and they failed too.
   - `knowledge: Lowering and lower-std | A written type becomes a checker type in written_ty (declared.nika) and is read back from ledger text by pointed_at (ty.nika), so both change together.`
6. **Traps:**
   - `Fact: Lowering and lower-std | When a checker type starts to accept T?, probe argument, let, assignment, result, struct field, map read and list element: each opens the option in its own emitter place.`
   - `Fact: Core | nikaia fmt also reshapes old hunks in check_consts, check_core_leaves and check_core_places (#4100), so diff after fmt and restore them.`
   - `Fact: Core | Run pre-push.nika in the background when compiler sources are staged: its expectations step ran 1094 tests and, with a few short checks before it, passed the 600 s limit (2026-12-24, 5328a04c).`
7. **Same area:**
   - `Fact: Views of runs | ref Array[T]? is Ty::Nullable(Ty::Pointed{slice}) and Option<&[T]> below; only an extern parameter reads it as a run of T? (extern_run_parameters in ledger_items.nika, ADR-c-boundary-v2 D14), 2026-12-24, 5328a04c.`
   - `Fact: Views of runs | An owned list's option is opened by emit_run_opening, and a map read, already an option of a view, by emit_run_whole (emit_core_args.nika), 2026-12-24, 5328a04c.`
