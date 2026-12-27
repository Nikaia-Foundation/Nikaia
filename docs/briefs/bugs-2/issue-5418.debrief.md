1. **Cost:** waiting on checks cost the most: the build cycle, which an interruption killed once and I ran again, then the neighbour tests and pre-push. The cause itself took three calls, since the issue had traced it.
2. **Looked up:** the `Expr`/`Stmt` forms in `ast.nika`, the callers of `branch_can_fail`, its partial copy in `emit_grammar.nika`, and the `fallible_loops` and `settle_lets` facts. The brief could have named the copy.
3. **Checks:**
   - Ran: 26 probes on the old and new binary, the `lower-std` fixpoint, clippy, `unproved --check`, seven test filters, `test --known`, `warnings.nika` and pre-push.
   - Wasted: the first probe run on the new binary, because my script mixed stderr warnings into the output. The `fallback` and `throw` filters ran twice, because `head -12` cut off their totals. `warnings.nika` ran twice, since pre-push also runs it.
4. **One change:** `builder.md` could give one test command that takes several filters and prints only failures and totals (`grep -E 'FAILED|test result'`).
5. **Issue lacked:**
   - `broke I7`: the traced cause was run only as `if` and `match`; cast, f-string, list, struct, tuple, `with`, loops in a block, `catch` handlers and `async(race)` arms failed too.
   - `knowledge: Lowering and lower-std | branch_can_fail in emit_below.nika decides whether a ?? fallback, a select or race arm, or a grammar action can fail, so a new Expr or Stmt form needs an arm there.`
6. **Traps:**
   - `Fact: Probes | Read a probe's stdout apart from its stderr, since unused-item warnings fill the first lines and hide the result.`
   - `Fact: Core | nikaia test --known leaves the first line "// Known defect: ..." in the test it moves, so reword it before the commit.`
   - `Fact: Core | A test range a..b that means to include its end needs the comment "// the end included", or range_spelling turns red (487525d93f).`
7. `Fact: none`
