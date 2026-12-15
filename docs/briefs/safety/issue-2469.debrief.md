1. **Most cost:** finding the right place to change. The guard fact comes from `prover_if` and `prover_expr_stmt` in `prover_walk.nika`, not from the raw-sink code (`raw_sink_guarded`). Grepping for `is_component`, then `always_leaves`, then `prover_join` took about 8 turns. Each build and test cycle took about 10 minutes of waiting.
2. **Looked up:** that `process::exit` throws `Exit` (ADR-345, `process.rs`); that the checker has no never type (`check_shapes.nika`, `CheckState::exits`); and that `panic` is already special-cased in `prover_expr_stmt`. The brief could have named `prover_expr_stmt` and ADR-345.
3. **Checks:** issue probe on old and new binary, new test (fails-before and both settings), guard tests (both settings), the 30 tests that use `process::exit`, fmt, pre-push. Nothing was wasted. The return-value probe showed a shape that fails for another reason, which kept it out of the test.
4. **Brief change:** for prover issues, give `prover_expr_stmt` and `prover_if` as the place where a branch that "always leaves" is decided.
5. **Issue judgement:**
   - `wrong I7`: "the type checker already treats a Never-returning call for reachability" is false. There is no never type; only `panic` is treated so.
   - `broke I7`: no file or function was named for the cause, not even as `suspected`.
6. **Facts for the next builder:**
   - `Fact: Lowering | Nikaia has no never type (check_shapes.nika CheckState::exits counts only throw, return and the prelude panic), so a call that never returns is special-cased by name, as panic is in prover_expr_stmt.`
   - `Fact: Core | In the prover, the facts after a guard come from prover_if, using the bool prover_block returns ("always leaves"); a new kind of leaving branch goes in prover_expr_stmt.`
