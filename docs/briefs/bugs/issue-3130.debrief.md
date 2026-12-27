1. **Most time:** one wasted build cycle, about 10 minutes. I put the fix in the `Expr::Spawn` branch because the issue's suspected cause pointed there. But `async fn { … }` is parsed as `Expr::Async(closure)`, so the first build changed nothing.
2. **Looked up:** how the parser builds each `async` form (`parser/mod.rs` `async_expr`). I also read the #3127 commit to find `check_core_stmt_tail_catches_unused` and the `discarded` mark. A table of which node each `async` form becomes would have saved the wrong first try.
3. **Checks run:** issue probe on HEAD, and the draft test with `check` on `$NIKAIA_OLD` (fails-before, 6× NK1103). Then two build cycles, a fixpoint md5 check, the new test with `--both-settings`, the two #3127 tests, pre-push and a used-value refusal probe. Wasted: the first cycle. The first test draft also drew NK2110 because a task was the last statement of its group; a `check` caught that in seconds.
4. **One change:** builder.md should say "find the AST node of a surface form before trusting a suspected function". A parse dump command, or the `where.nika` output for the parser rule, would do it.
5. **What the issue lacked:**
   - `wrong I7`: the suspected `check_core_ops_spawn`/`check_core_ops_task` is not on the path. The real place is the `Expr::Async` branch of `check_core_value_of`, and the lowering needed no change.
   - `knowledge: Core | async fn { … } and async e parse as Expr::Async; only async(detached|handle|deferred) fn parse as Expr::Spawn.`
6. Traps for the next builder:
   - `Fact: Core | `async fn { … }` is `Expr::Async(closure)` in the checker (check_core_value_of), not `Expr::Spawn`: only `async(detached)`, `async(handle)` and `deferred` forms are `Spawn`.`
   - `Fact: Probes | A task that is the last statement of its `async { }` group draws NK2110, so a probe of a task statement puts another statement after it.`
   - `Fact: Probes | `scripts/probe.nika --file` refuses a path outside the working directory, so run `target/fast/nikaia run F.nika` from the scratchpad instead.`
7. Fact: none (no topic section named; this was checker work, with no measuring).
