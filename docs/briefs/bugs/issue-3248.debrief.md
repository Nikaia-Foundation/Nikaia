1. **Most cost.** The `field` filter run (about 238 programs, `--both-settings`) took the most time. It ran three times: two runs showed about 10 transient "settings disagree" failures on a cold cache, and the third passed. Second was the shorthand `K { g }`. A field with no value never reaches `check_core_literal_by_use`, so it needed its own way into `check_core_a_kept_lambda`, and I only found that from a rustc mismatched-types error after a full cycle.
2. **Looked up.** Where `run_code`, `kept_fn_copies` and `let_lambdas` are set, and how `check_core_a_kept_lambda` reaches an untyped `let` lambda. I also had to learn that `check_core_places_a_declared_field` handles a shorthand field apart from the other fields. The brief named `check_core_stmt_handed_in` (correct) but none of these.
3. **Checks.**
   - Useful: the probe on the old binary, the two new tests run first against the unfixed binaries, the lambda/untyped/kept_fn/field filters, the fixpoint (a second `cargo build` that rebuilt nothing), clippy and pre-push.
   - Wasted: the NK1245 and NK1343 filters, which match no test name, and the two flaky `field` reruns.
4. **One change.** builder.md should say that `--filter` matches program names, not NK codes in a test's `.stderr`. It should also say that "settings disagree" on a cold cache is retried once before anyone reads it as a failure.
5. **What the issue lacked.**
   - `knowledge: Lowering | a shorthand struct field (H { g }) is checked in check_core_places_a_declared_field with value == null and never passes through check_core_literal_by_use, so it needs its own call to the kept-lambda path.`
   - `rules-gap`: the issue's probe used one field once. A probe using the lambda twice would have shown the second defect, the move error NK1343 already on HEAD, from the start.
6. **Traps.**
   - Fact: Lowering | an untyped let lambda's first read is checked while it is still in run_code, so whoever moves it out of run_code must also add the read's id to kept_fn_copies, or a second use reads a moved value (#1031).
   - Fact: Core | `nikaia test --filter` matches program names only; filtering by an NK code runs nothing and reports nothing.
7. Fact: none (no topic section named; nothing measured).
