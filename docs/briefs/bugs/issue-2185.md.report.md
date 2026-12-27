Result: done
Files: none
Commit: none
Body: closed as by design: ADR-024 D7 "A finding names the statement, not the expression" and ADR-300 D4 ("Expressions are not [recorded], so a type error inside a statement is reported on that statement: `let x = f(g(y))` blames the whole `let`"); a match arm body is an expression (ast.nika `MatchArm.body: Expr`), so its enclosing statement is the `let`. Expressions carry no span (`Expr::Coalesce { value, fallback, id }`, `Expr::LitStr { text, id }`); only `Expr::Binary` has one (ADR-081 D1), and ADR-081 section 4 leaves "spans on every other expression" until something needs them. Probes on HEAD 7bf83a9c6 (`target/fast/nikaia check`): the issue's `match` probe gives NK1216 at 6:9 on `let part = match field.value {`; `let names = match false { true => "", false => "use a::{{B, C}};", }` gives NK1111 at 2:5; and a `??` written directly in a `let` split over two lines (`let part =` / `x ?? 0`, `x: i64`) gives NK1216 at 3:5 on `let part =`, and `let names =` / `"use a::{{B, C}};"` gives NK1111 at 5:5: the direct form also points at the statement, so the two shapes behave alike. The callers (check_core_ops.nika `check_core_ops_coalesce` -> check_fields.nika `nothing_to_fall_back_from`; check_core_expr.nika `check_core_expr_text` -> check_host.nika `unmarked_hole`) pass on the statement span on purpose, since no expression span exists to pass. Pointing a caret inside a statement needs expression spans in the parser, which is a language-tooling decision (ADR-024 D7 waits on it), not a defect fix.
Fixes: none
Pushed: none
Tests: none run beyond the probes in Body (nothing changed)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: wrong I7: the Found says the callers "receive the enclosing statement's span, not the expression's", but no expression span exists to pass (only `Expr::Binary` carries one, ADR-081 D1), and its claim that a `??` written directly in a `let` points at the `??` is false: a two-line `let part =` / `x ?? 0` gives NK1216 on the `let` line too, so a single-line `let` only looked right; broke I6: the behaviour is decided by ADR-024 D7 and ADR-300 D4, which the Found did not check
Owner: should NK1216, NK1111 and other checker findings get expression-level spans (ADR-024 D7 says "the day expressions carry spans, both checks get narrower"), so that a warning inside a multi-line `match` arm points at its line and not the `let`?
Comment: none
Friction: none
Disk freed: none (cache target/nikaia-project-tests 560M, / 13G free; no new entry over 100 MB)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
