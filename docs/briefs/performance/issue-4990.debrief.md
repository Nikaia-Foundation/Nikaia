1. Waiting cost the most time: about 25 minutes for the driver's re-lower and build after its merge (HEAD did not build until then), then three build and `lower-std` cycles. The second cycle came from direct reads (`all.get(7) == none`), which my first matrix missed; the third from needless lowering churn on `x == ["a"]`.
2. I had to look up where comparisons are decided (`check_core_ops_equal`, `a_view_compared_with_a_value` in `check_reads.nika`), where they are written (`emit_core_flow.nika`), and how a list literal is typed (`check_core_list_literal`).
3. Ran: about 150 probes on old and new binaries, `--known`, ten `tests/compiler` filters at both settings, `it units::`, clippy, fmt, the fixpoint, pre-push.
   - Wasted: the first clippy and filter runs (my `head`/`tail` hid the result), and one pre-push, red on an NK1395 warning in my own test.
4. In the driver: start the builder only once the merge's re-lowering is committed and the build is green.
5. - `broke I7`: the cause was unknown, and only two shapes of the family were named (tuples, options, nested and named lists failed too).
   - `rules-gap`: #4780 was named as possibly the same, but its text was not inlined, so I could not compare it.
   - `knowledge: Lowering and lower-std | An element read past a jump is a reference below, but its binding is often typed as the value (enums, text, an if or match of reads), so ask check_core_stmt_got_compared, not the type.`
6. - `Fact: Core | nikaia test --bless does not create a missing expectation file: create an empty NAME.stderr first.`
   - `Fact: Core | A new test program that calls a pure function with literal arguments in a loop draws NK1395 and turns pre-push's warnings step red, so make the value before the loop.`
   - `Fact: Probes | Give a view or comparison probe a struct, an enum with text, a String, a small copied struct and an i64 element, since each is typed or lowered differently.`
7. - `Fact: Comparisons of views and values | The checker records how sides differ in compared_views, compared_parts, ordered_texts and compared_numbers (check_facts.nika), and emit_core_flow.nika writes them.`
   - `Fact: Comparisons of views and values | Check with nikaia test --both-settings --project tests/compiler --filter compare (56 tests), tuple_ (113) and option_ (67), all green on 2026-12-24 with the build committed as a21ba2d5.`
