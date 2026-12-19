1. **What cost the most:** about 8 turns finding out that the checker's findings are keyed to statements. I grepped the two warning sites and their callers, found that `Expr` has no span field, then read ADR-081, ADR-300 and finally ADR-024 D7. Building and testing cost nothing: no build was needed and the binary was already current.
2. **What I looked up that the brief could have handed me:** ADR-024 D7 ("a finding names the statement") and ADR-300 D4 (expressions are not recorded). I also had to find that `ast.nika` `Expr::Coalesce` and `Expr::LitStr` carry only an `id`, and that only `Expr::Binary` has a span (ADR-081 D1).
3. **Checks run:** the binary-vs-HEAD freshness check, the issue's two probes (`target/fast/nikaia check`), one two-line direct-`let` probe, which disproved the issue's comparison case, and the disk check. One probe was wasted: `c.nika`, an `i64?` coalesce that cannot warn at all.
4. **One change that would have saved the most:** have the driver test a `Found:` that claims a wrong caret position against `syntax.nika -- span` or ADR-024 D7 before filing it. Or give builder.md one line saying that checker findings point at statements by design.
5. **What the issue lacked:**
   - wrong I7: it blamed the callers for passing the statement's span, but no expression span exists to pass.
   - wrong I5: "it does point at the `??` written directly in a `let`" holds only because a one-line `let` puts the `??` on the same line.
   - broke I6: it did not check ADR-024 D7 or ADR-300 D4, which decide this behaviour.
   - knowledge: Core | a checker `CheckFinding` span is the enclosing statement's; only `Expr::Binary` carries its own span.
6. Fact: Core | Checker findings point at the enclosing statement by design (ADR-024 D7, ADR-300 D4), so a caret on a multi-line statement's first line is no defect: probe the direct form over two lines before filing.
   Fact: Probes | To test a claim about which line a warning lands on, split the statement over several lines, since a one-line probe cannot tell the statement from the expression.
7. Fact: none (I worked in no topic section; the only figures, 560M cache and 13G free on 2026-11-22 at 7bf83a9c6, are in the report).

One slip of mine: the report holds `Fixes: none`, which the rules forbid. It is harmless here because nothing was committed, but a later report should leave that line out.
