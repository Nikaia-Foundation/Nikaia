1. **Most cost:** four build cycles of 10–15 minutes each. Twice the rule I'd written turned out too wide, and each time the next cycle showed it: first drops across 66 lowered files, then E0382 on `extend(fails)` inside an `if`, which reads as a `Stmt::Expr`. I could have caught both on the old binary first by grepping the lowered `drop(` lines.
2. **Lookups:** the AST variant spellings (`Expr::ListLit`, `Expr::Block(_, _)`, an `if` statement being a `Stmt::Expr(Expr::If)`) and where `names_in` lives. The issue already named the function, which saved the search.
3. **Checks:** useful were the probe matrix on the old binary (7 shapes, which found 4 more failing ones and the separate tuple defect), the fails-before run, the `--filter` runs, clippy on `nikaia-std --features compiler`, and pre-push. Wasted were the background `git log -S` (no output before the timeout) and the build that broke on E0382.
4. **One change to builder.md:** "After a checker change that adds facts (drops, rebinds), run `git diff --stat lowered/` after the new binary's first `lower-std`. If files you didn't touch change, read their hunks before building: each is a new site of your rule, and each must compile."
5. **What the issue lacked:**
   - `knowledge: Lowering and lower-std | an emitted `drop(list)` after a compound statement (`if`, loop) reads a moved value, because `check_core_stmt_hands_on` sees only top-level calls and `let`s.`
   - `rules-gap: the Found named only the struct shape; `Vec[String]` and `Vec[ref String]` filled by push fail for the same cause, and a neighbour-shape matrix in the Found would have shown that.`
   - Otherwise the issue held what the rules ask (probe, expected output with its ADR, traced cause).
6. Traps for the next builder:
   - Fact: Lowering and lower-std | A checker rule that widens `view_list_drops` touches every std function with a matching list, so a new drop kind must be narrowed (fresh list literal, last use is a call or a simple `let`) before it lowers std cleanly.
   - Fact: Lowering and lower-std | In the checker AST an `if` or `match` statement is `Stmt::Expr(Expr::If {..})`, so a test like "is a plain expression statement" also matches block statements.
7. Fact: none
