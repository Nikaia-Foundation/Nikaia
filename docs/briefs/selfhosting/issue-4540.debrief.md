1. **Most turns or time:** working out how the language treats a typed `let` over a place. I had to read the checker's `let` path (`check_core_stmt_let`, about 300 lines) and ADR-views-v5 D5. Waiting on the three build cycles took the most wall-clock time.
2. **Looked up:** where the typed annotation is written (`emit_stmt_annotation` in `emit_stmt.nika`) and that the checker records lent lets in `lent_lets`. I also looked up how `take_lend` makes an index read come back as `&T`, and how to start a new `.stderr` test (`--bless` needs an empty file first). A pointer to `emit_stmt_annotation` and D5 in the brief would have saved about 10 turns.
3. **Checks run:** probe matrices on the old and new binary, two build cycles plus a fixpoint, `--known`, `--both-settings` on the new tests, four filtered test runs and pre-push twice. Wasted: one stray `qs`-undeclared probe and the first `--bless` run, which wrote no file because the `.stderr` did not exist yet.
4. **One change:** builder.md should say how to write a new `.stderr` known test: `: > NAME.stderr`, then `nikaia test --filter NAME --bless` in `tests/`, then move it to `known/`.
5. **What the issue lacked:**
   - `wrong I7: the issue suspected a missing .clone(); the lowered line showed the let was lent (lent_lets) while emit_stmt_annotation still wrote the owned type, and a clone would have broken ADR-views-v5 D5 (a let over a place is a view)`
   - `rules-gap: the Found named only the Vec[T?] shape; the same defect hit Vec[String], Vec[P], P? and a struct field, and nothing asks the Found to try the non-nullable twin.`
6. **Traps for the next builder:**
   - `Fact: Lowering and lower-std | A typed let over a place is in lent_lets, so emit_stmt_annotation must write the view (&T); fixed in d9f5816d, and the checker binds the name as the view since ebc369a7.`
   - `Fact: Probes | nikaia test --bless does not create a missing .stderr: create it empty first (: > NAME.stderr), then bless.`
7. `Fact: none`
