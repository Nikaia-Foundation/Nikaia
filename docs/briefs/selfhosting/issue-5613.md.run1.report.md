Result: blocked
Files: none
Commit: none
Part: #5613
Pushed: none
Tests: none (no edit made). The issue's probe still draws NK2105 on HEAD 5bf528f6f7 (`$NIKAIA_OLD run`); probes run by hand, below.
Gate: green
Deviation: none
Found: a tuple on the left of `=` is a form no record decides, it is accepted by accident, and it lets a program read past the end of a list (no decision yet). Part I 2.1 *Taking a tuple apart* and ADR-356 D1 give the pattern to `let`, `for` and parameters only; no ADR or section found allows or refuses it at an assignment. The parser takes it because `assign_stmt` in `parser_grammar.nika` has `target:postfix_expr` (traced). Unchecked read, exit 0 (⏎ is a new line), `nikaia run`: fn pick(n: i64) -> (i64, i64) { ⏎ return (n * 50, 2) ⏎ } ⏎ fn main() throws { ⏎ let v = [1, 2, 3] ⏎ let mut i = 0 ⏎ let mut b = 0 ⏎ (i, b) = pick(2) ⏎ println(f"{v[i]} {b}") ⏎ } -- today prints `0 2`: `v[100]` of a 3-element list is lowered to `nikaia_std::proven::read`; expected the stop that `i = pick(2).0` in the same program gives, "index out of bounds: the len is 3 but the index is 100" (exit 101), or a refusal of the form. Cause suspected: the prover does not see `i` written, e.g. `assigned_root` in `bounds_body.nika` answers null for `Expr::Tuple` (settle it by handling the tuple there and in the assignment walk of `bounds_walk.nika`, then rerunning). Other shapes that fail today: `let a: Vec[i64] = []` (no `mut`) then `(a, b) = two()` gives NK1343 "cannot assign twice to immutable variable `a`"; `(a, 3) = two()` and `(a, b) += (1, 2)` give NK1343 "invalid left-hand side of assignment"; `(a, b) = (b, a)` of two lists, `(p.xs, p.n) = two()` and `((a, b), c) = (two(), 5)` give the issue's false NK2105; `(a, _) = two()` does not parse. Works: `(a, b) = (b, a)` of two numbers.
Needs: supervisor decision: is a tuple on the left of `=` part of the language? (A) Yes: it is `let (t1, t2) = v` followed by `a = t1`, `b = t2`; rewriting it that way before the checker would give every pass the plain assignments it already handles (not tried; the order in which `xs[f()]` targets are evaluated, `_`, nesting and `+=` need a sentence in the ADR). (B) No: refuse it at the target, which needs a reserved NK code and closes this issue as refused. Correcting only the NK2105 was not done: it would let more programs reach the unchecked read. Until decided, the unchecked read is live on `develop`.
Changelog: none
Issue: broke I6: the expected `1 2` cites no ADR or section, and none was found; wrong I7: the cause is not only the move: `check_core_stmt_assign` checks the target with `check_core_expr`, so `check_core_tuple` hands each name over (traced by reading, `check_core_call.nika`), and the prover and the `mut` check miss the writes too
Owner: none
Friction: none
Disk freed: none (nothing built; target/nikaia-project-tests 3.1G, / has 11G free)
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtgiwyAuS2FF64javP
Needs: #5642
