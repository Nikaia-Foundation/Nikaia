1. **Most time:** two build cycles (about 10 minutes each) and the test runs. The second cycle came from probing tail, assignment and method arguments with a flat list only after the first build.
2. **Looked up:** how a wanted type travels (`flow.lambda_expected`, `check_simd_wanted`, `array_literal`), ADR-152 D2/D4, ADR-362 D1-D3 and the uses listed in Part I 4.5.
3. **Checks:** probe matrix on the old and new binary, 8 test filters under both settings, 96 `it` tests, clippy, pre-push (1026 expectations), and the new tests on the old binary. Wasted: filter `list_literal` (inside `literal`), filter `nk1157` (printed no result), and two `--bless` runs that wrote nothing.
4. **One change:** have `builder.md` say "probe each use (let, argument, method argument, field, return, tail, assignment, `comptime`) with the simplest form too, before the first build". That would have saved the second cycle.
5. **Issue:**
   - `wrong I5`: *Done when* lists the `Array[Array[i64, 2], 3]` form in a `let` as left, but it already printed `0`.
   - `broke I7`: the comment gives the cause without a file or function, or the word `traced` or `suspected`.
   - `rules-gap`: it did not say which uses of the literal count; only `let` was named, while arguments, fields, results and assignments failed too.
   - `knowledge: Core | A list literal becomes an array in two steps: flow.lambda_expected hands the wanted type down, and array_literal in check_numbers2.nika records the array after the walk.`
6. **Traps:**
   - `Fact: Core | nikaia test --bless wrote no .stderr for a new refusal test until an empty .stderr file stood beside it (issue-643, 2026-12-23).`
   - `Fact: Core | nikaia fmt on check_core_args.nika, check_simd.nika and check_values.nika re-indents untouched if heads (#4100), so reverse those hunks before the build.`
7. **Same area next:**
   - `Fact: List literals and arrays | array_literal in check_numbers2.nika descends through lists only: a tuple part, a T? and an if or match arm still give NK1103 or NK1104 (6be577d4, 2026-12-23).`
   - `Fact: List literals and arrays | bt_expr in build_eval.nika has no arm for Expr::ListRepeat, so a comptime [v; n] is NK1127 (6be577d4, 2026-12-23).`
   - `Fact: List literals and arrays | Test with nikaia test --both-settings --filter literal in tests/compiler: 141 passed (working tree of 6be577d4, 2026-12-23).`
