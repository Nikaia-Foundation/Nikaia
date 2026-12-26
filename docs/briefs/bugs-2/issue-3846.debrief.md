1. Most time went to three `lower-std`/build cycles. The first `lower-std` was wasted: I changed the signature of `named_error` and missed its caller in `emit_core_below.nika`, about 5 minutes. After that, two rounds of clippy, pre-push and tests.
2. I had to look up how the emitter picks a failure channel (`EmitScope`, `sum_of`, `named_error`, `box_opening`), how a pausing `par_iter` step is written (`emit_call_fan_entry`, `par::kept_failures`), and ADR-280 D11 and ADR-async-v7 D26.
3. Checks: the probe matrix, `lower-std` fixpoint, clippy, pre-push (989 expectations), and `nikaia test --both-settings` (247, then 334 tests). Wasted: the first `lower-std`, and probes that failed on my own syntax (`throws Boom`, `async::sleep`).
4. In builder.md: before the first `lower-std`, grep every caller of a function whose signature changes, and always start that run in the background.
5. What the issue lacked:
   - `wrong I7`: it suspected kind 3 in `emit_core_calls.nika`; the cause was `emit_core_throw` in `emit_core_flow.nika`, which asked the enclosing function's set. My report says `Issue: complete`, which missed this.
   - `broke I7`: only `for_each` was named; `map`, `filter`, a list's own `map` and `par_iter` failed the same way.
   - `broke I5`: the probe lacked `struct Boom` and its `impl Error`.
6. Traps:
   - Fact: Lowering and lower-std | A lambda's `EmitScope` has an empty `function`, so ask `set_in(scope)` or `sum_in(scope)` for what it fails with, never `sum_of(scope.function)`.
   - Fact: Probes | `throws` takes no error type, and a sleep in a probe is `use std::time` with `time::sleep(1.millis())`.
   - Fact: Lowering and lower-std | The old binary's `lower-std` took 5m17s after edits to seven `emit_*.nika` files (2026-12-23, working tree on f1bb6904f8), so run it in the background.
7. For the next builder in this area:
   - Fact: Failure channels | Key files: `emit_core_flow.nika` (`emit_core_throw`, `emit_core_closure`), `emit_sums.nika` (`channel_of`, `box_opening`), `check_core_call_on.nika` (`check_core_call_on_failed_through`), `check_core_expr.nika` (`check_core_expr_throw`).
   - Fact: Failure channels | Touched tests: `nikaia test --both-settings` with filters lambda, failing, fails, throw, par_iter, catch, handler, error; 334 passed (2026-12-23, d39b7f42).
