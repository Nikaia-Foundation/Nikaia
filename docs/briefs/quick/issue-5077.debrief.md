1. **Cost:** four `lower-std`/build cycles of about 10 minutes each. The first was the main fix, the second three missed shapes, the third four neighbouring shapes, and the fourth the assignment case, which I probed only when writing the report. A stray `cat >> /dev/null` also hung one command and forced a restart.
2. **Looked up:** the pass itself (`check_core_view_lists_end`, facts `view_list_drops`), its emission sites, and which tree walks enter blocks. No ADR was needed.
3. **Checks:** 45 or so probes on the old and new binary, `test --known`, `lower-std` fixpoint, clippy, pre-push, and `tests/compiler` by filter. Clippy, pre-push and the `view`/`list` filters ran twice because of the late assignment fix; the first round was wasted.
4. **One change:** in `builder.md`, ask that the probe matrix for a path or borrow defect list every statement form (`let`, assignment, `return`, value, arm, loop, `??`, `catch`) before the first build.
5. **Issue:**
   - `broke I7`: the cause held, but its other forms (`else`, arm, loop, `??`, handler, a way out before the last use) were not run or named.
   - `knowledge: Lowering and lower-std | A list of views is ended by check_core_view_lists_end (check_core_stmt.nika) through facts.view_list_drops, which emit_view_list_drops writes.`
6. **Traps:**
   - Fact: Lowering and lower-std | A one-statement block is written by its own branch of `emit_stmt_block_written`, so text added after a statement must be added there as well as in the block loop.
   - Fact: Lowering and lower-std | A fact keyed by an expression's `node_key` and read in `emit_expr` fires wherever that expression is written, so a fact about the `if` around a condition needs another key, such as `-1 - node_key(cond)`.
   - Fact: Core | `visited_in_stmt` (emit_walk.nika) enters nested blocks and lambdas but skips match guards, while `check_visit_stmt` visits guards and stays out of blocks.
7. **Next in this area (list-of-views ends):**
   - Fact: Views and list ends | `check_view_ends.nika` ends a list of views on each path through nested statements, and `the_list_stays` refuses any path where the list may be handed on.
   - Fact: Views and list ends | Still NK1343 on 2026-12-25 (85cf8aa3): a list of tuples holding views, and a list read inside a lambda in the condition.
   - Fact: Views and list ends | The path-wise ends changed no lowered file beyond the edited sources' own, by the `lower-std` fixpoint of 2026-12-25 (85cf8aa3).
