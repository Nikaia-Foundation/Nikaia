1. **Most cost:** a lowering lifetime defect that the reused lists exposed. The lowering wrote `nodes: ref Vec[ref Expr]` as `&'a Vec<&'a Expr>`, and rustc refused the code. Fixing it took three emitter attempts: the `&'a` branch, then `Inner`, then cutting `'a` off the spelled type. Each attempt cost a cycle, plus a bootstrap that hand-patched one lowered signature. Second cost: ruling out two `it` failures that predate my change, which took a full re-lower and rebuild at HEAD.
2. **Looked up:** how `emit_function.nika` chooses a parameter's reference and `EmitLifetimes` mode. Also which files the `sequences` corpus reads (`src/compiler/*.nika`), and that `print` writes no newline in a `.stdout` test.
3. **Checks:** the callgrind runs with `--separate-callers3` were essential, and so were the `check --bounds` gate diff and the `it` filters. Wasted: the first cycle (killed), the `Inner` cycle, and two corpus runs with only some sources swapped. The test result depends on the lowered checker code, not on the source files it reads.
4. **One change:** builder.md should hold a bootstrap recipe for when a fix in the emitter is needed to lower your own new code. That recipe is: patch the lowered line by hand for the first build, then let the fixpoint rewrite it.
5. **What the issue lacked:**
   - `wrong I7`: the issue says `list[..<0]` empties a list, but a part of a `Vec` is a type error; `clear()` or `truncate` work.
   - `rules-gap`: the issue's 15k target assumed presizing helps. But `grown` also counts every list's first allocation, so only reusing lists helps. `merged_ids` was the one place where presizing removed it.
   - `knowledge: Lowering | A lent ref Vec[ref T] stored element-wise was lowered as &'a Vec<&'a T> (fixed in 702ffcf7)`.
6. Fact: Core | `it::sequences` (15 > 14 unanswered calls) and `check_deep_nesting::a_method_chain…` (stack overflow) already fail on dc372dea9, so a builder need not chase them.
   Fact: Lowering | No `EmitLifetimes` mode writes an elided outer `&` around a named inner `&'a`; `emit_stores_its_elements` cuts `'a` off the spelled `&'a Vec<` instead.
   Fact: Core | `pkill -f "nikaia lower-std"` matches every session's lower-std; stop only your own background task.
7. Fact: Performance | Measure with `valgrind --tool=callgrind --separate-callers3='*list::grown*' target/fast/nikaia check --bounds scripts/gate.nika`, then `callgrind_annotate --tree=caller`.
   Fact: Performance | grown<i64> calls: 79,118 at dc372dea9, 51,511 at 702ffcf7 (2026-12-06). Total Ir: 868.0M, then 861.5M.
   Fact: Performance | Next site: the `waiting` list in `check_visit_expr_blocks_into`, reached through the `check_visit_stmt_blocks` wrapper (11.5k grown calls at 702ffcf7).
