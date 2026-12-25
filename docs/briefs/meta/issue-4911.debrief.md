My context was compacted mid-run, so (1) to (3) rest on its summary for the early part; I have no turn counts.

1. **Cost:** several rounds of build and `lower-std`, because failing shapes surfaced one after another (`Self::m(..)` in a body, a literal in a `T` slot, methods from another file, then from a package). A wait loop in my own cycle script also hung until I killed it.
2. **Looked up:** where a function named as a value is read. That is `check_core_expr.nika` (variable and path), `check_arguments.nika`, `emit_core_args.nika` (`emit_arg_lent_params`), `keeps.nika`, `lends.nika` and `node_numbers.nika`.
3. **Checks:** path-against-bare probes, 16 `tests/compiler` filters in both settings, `it` (text_tiers, units), clippy, fmt, `lower-std` fixpoint, pre-push. `lent` ran twice, since `lends.nika` changed after the first run. The wide filters (option 129, package 57, beside 97) showed no failure in the final round.
4. **One change:** have the brief ask for a probe matrix before the first build: own file, second file and package, times `ref self`/`self`/text parameter, times handed over/bound/kept.
5. **Issue lacked:**
   - `rules-gap`: no probe for a method declared in another file or a package, which failed for separate causes (NK1343, NK1245).
   - `knowledge: Lowering | A closure around a method calls it on its receiver (a0.tk(a1)), so the use site need not know how self is lowered.`
6. **Traps:**
   - Fact: Core | When commit.nika notes that it could not update the shared index, run `git status --short` first; if it is clean, the suggested `git restore --staged` is not needed.
   - Fact: Core | A function value fix is probed with the method in the same file, a second file and a package, since each can fail for its own cause.
7. **Same area next:**
   - Fact: Function values | The path and bare forms are read in check_core_expr.nika and check_arguments.nika and lowered in emit_core_args.nika; keeps.nika decides whether naming a function forces its parameters by value.
   - Fact: Function values | Measure with `target/fast/nikaia test --both-settings --project tests/compiler --filter function_value` (14 passed, 2026-12-25, this run) and `--filter lent` (218 passed, 2026-12-25, 5da47e2d).
   - Fact: Function values | `fs[0](2)` on a list of functions still draws NK1245, while `let g = fs[0]` then `g(2)` works (2026-12-25, 5da47e2d).
