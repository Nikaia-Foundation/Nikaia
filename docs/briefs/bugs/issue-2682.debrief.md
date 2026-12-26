1. **Most cost:** one wasted build cycle. I read `bound` after `CheckLocal::free(name, bound, id)` had moved it, so the old binary's `lower-std` refused it with NK2105. The background cycle went on to build anyway, so that build was for nothing. A second full cycle went on rewording the message for an in-place lambda, after the first test run printed `…` as its name.
2. **Looked up:** the lambda typing path (`check_core_ops_closure` returns `Ty::Unknown`), the `let` binding path (`check_core_stmt_let`, `CheckLocal`), and Part I 5.3 with ADR-lambdas-v2 D5, to settle NK1171 against NK1245. The issue named `check_core_call_on`'s `!has_name` branch, which helped. It did not name the function where the lambda's type is made, or where a `let` binds a local.
3. **Checks run:** issue probe, matrix of 5 shapes on the old binary, 3 cycles, new test at both settings, fails-before on `$NIKAIA_OLD`, `code_has_no_methods`, `--filter lambda` (74), pre-push. Wasted: the first cycle's build after a refused `lower-std`, a no-op `sleep` task, and a `--bless` run that wrote no `.stderr`.
4. **One change to builder.md:** run the cycle chain with `&&` (or `set -e`), so a refusal from the first `lower-std` stops the build.
5. **Issue judgement:**
   - knowledge: Core | A `let`-bound untyped lambda's local has `Ty::Unknown`; per-binding facts go in a `CheckFlow` set keyed by `local.id`, as `made_elements` does.
   - rules-gap: the issue gave NK1171 as the expected result but did not cite Part I 5.3 / ADR-lambdas-v2 D5, which make `h(1)` NK1245 on purpose; without that, the expected result had to be worked out by hand.
6. **Traps:**
   - Fact: Lowering and lower-std | In `check_core_stmt_let`, `bound` is moved into `CheckLocal::free`; read `local.ty` after that line, or `lower-std` refuses with NK2105.
   - Fact: Core | `nikaia test --bless` writes no `.stderr` for a new program the checker refuses; copy the refusal out of the failure text by hand.
   - Fact: Lowering and lower-std | The cycle line runs the build even when the first `lower-std` refuses; read its output before waiting for the build.
7. **Work area:**
   - Fact: none
