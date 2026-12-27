1. **Most time:** two build cycles of about 8 minutes each. The second came only because I probed the wrong programs (`with { run: <failing lambda> }`) after the first build. Pre-push's `expectations` step took another 7.5 minutes.
2. **Looked up:** ADR-351 D3/D4, and where a field's error set is made (`params_as_places` and `throws_places` in `throws.nika`) and read (`check_core_args.nika`, `code_throws`).
3. **Checks:** both `lower-std` cycles, probes on the old and new binary, `test --known`, six `nikaia test` filters, clippy, fmt, 135 Rust tests, pre-push (1171 expectations). Wasted: one `lower-std` on `if let`, one on a function name already used in the package, and one `--bless` with no `.stderr` file. The `with_` filter was too broad (204 tests).
4. **One change:** `builder.md` should say: when a fix removes a refusal, probe on the old binary, before the first build, every wrong program that refusal also caught. That would have saved one cycle.
5. **Issue:**
   - `wrong I7`: it says one file needs no `throws`; one file draws the same NK2605, and the `pub` field is the cause.
   - `broke I6`: the expected result names no ADR or specification section (ADR-351 D3, Part I 7.1).
   - `knowledge: Core | The error set of a code field or code parameter is made in throws_places (throws.nika) and read through code_throws at the call.`
6. **Traps:**
   - `Fact: Probes | A fix that removes a refusal can uncover a store the checker never refused (NK1343), so probe a literal, a with, an assignment, a push and a list literal with failing code before the first build.`
   - `Fact: Core | nikaia test --bless fills only an expectation file that exists: create an empty NAME.stderr first.`
   - `Fact: Lowering and lower-std | A new private function in a compiler .nika must have a name no other file of the package uses (NK1148); grep for "fn NAME(" first.`
7. **Work area:**
   - `Fact: Function values and throws | Key files: throws.nika (places and sets), check_core_places.nika (literal and with fields), check_core_args.nika (calls through a field, infallible_fn_values), check_core_ops.nika (NK1102 for a lambda).`
   - `Fact: Function values and throws | Still NK1343 on 0e720c82 (2026-12-25): a non-failing function value held by a name or parameter and given to a throws place, and a failing declared function pushed into a list of code typed without throws.`
