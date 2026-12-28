1. Most time went on four `lower-std`/build cycles. The second and third fixed my own slips: branches missed or wrongly refused, then `emit_arg_names_a_place`, which leaves out elements. Finding which fact says "a `&` is written here" cost the most reading.
2. I had to look up that ADR-294 D9.1 and NK1350 decide the copying case and ADR-views-v5 D11 the moving one, that the refusal lives in `view_changes.nika`, and that `lent_args`/`lent_reads` hold the lending.
3. Checks: 82 call shapes on the old and new binary (the most useful: they caught two regressions of mine), 3 new tests with a fails-before run on the first two, 873 filtered tests, pre-push with 1015 expectations, 158 `it` tests, clippy. Wasted: two shape batches whose shared header did not compile, and part of the 873, which overlap the expectations step.
4. A line in `builder.md`: for a new refusal, run the neighbour shapes that build today (fields already holding a view, scalars at a type variable, branches) before the first build, and try the help's way out with `--deny-warnings`.
5. What the issue lacked:
   - `broke I6`: no governing decision named; "build or refuse" was left open.
   - `knowledge: Core | NK2305 for a call that lends a place mut and reads it too is made in view_changes.nika (vc_view_beside_mut for functions, vc_receiver_lent for methods).`
6. Traps:
   - `Fact: Core | emit_arg_names_a_place is false for an element (xs[0]); vc_is_a_place covers variables, fields and elements.`
   - `Fact: Core | A help that says .clone() is wrong for a type that copies by itself: NK1350 refuses that clone under --deny-warnings.`
   - `Fact: Core | A text field that already holds a view is handed on as a copy (f(l.rest, l) builds), so a borrow check on arguments must ask lent_args, not the shape of the place.`
7. For the same area:
   - `Fact: Views and lending | lent_args holds the arguments written with a &, lent_reads the places lent at the end of a branch, read_ahead those copied before the call lends their root mut (2e096221, 2026-12-24).`
   - `Fact: Views and lending | A new fact for view_changes.nika passes through VcAsk, check_walked.nika, emit_contracts.nika, crates/nikaia/src/ledger_columns.nika, view_changes.rs and check/host.rs (2e096221, 2026-12-24).`
