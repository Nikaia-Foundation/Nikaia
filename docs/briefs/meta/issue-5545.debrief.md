1. **Cost:** the checks. The background batch (clippy, `warnings.nika`, `lower-std`, pre-push) took about 15 minutes and the six test filters about 6. In turns, it was the probe matrix of about 25 shapes, plus one cycle lost to a parse error (`before ?? last.len() as i64`).
2. **Looked up:** how a kept lambda's taking reaches NK2101 and NK2105 (`takes_of_a_lambda`, `moved_into_a_task`, `a_task_took_what_is_used_again`, `taken_by_a_task_in_a_loop`), and whether the leftover failures were already filed (#4870, #5185, #5287).
3. **Checks:** both new tests in both settings, six related filters in the default setting, fixpoint, fmt, clippy, `warnings.nika`, pre-push.
   - Wasted: `warnings.nika` on its own, twice, since pre-push counts the same census; a second clippy run, because my `head -20` cut the first one's output; a second run of the probe matrix.
4. **One change:** `builder.md` should say that pre-push covers the warnings census, so `warnings.nika` runs alone only on a new test file.
5. **Issue lacked** (my report says `complete`; the first point is a correction to that):
   - `rules-gap`: a `suspected` cause need not list its other shapes. The `let` outside a loop (false NK2105), the reassigned capture (false NK2101) and the shadowed capture (NK1343) came from the same cause, and I had to find them.
   - `knowledge: Lowering | An untyped let of a lambda that a later use keeps is lowered as Kept(Arc::new(move ...)) at the let, so its captures move there.`
6. **Traps:**
   - `Fact: Syntax gaps | a ?? b as i64 is a parse error; write a ?? (b as i64).`
   - `Fact: Core | gh issue list and gh issue view fail with 403 (GraphQL); use gh api repos/... and gh api search/issues.`
   - `Fact: Core | nikaia test can rewrite the toolchain line of tests/compiler/nikaia.lock when the local rustc differs from the committed one; leave that file out of the commit.`
7. **Same area** (a new topic, Kept lambdas):
   - `Fact: Kept lambdas | Start at check_core_a_kept_let_lambda and check_core_a_lambda_kept_at_its_let (check_core_leaves.nika), CheckLambdaLet (check_flow.nika) and check_takes.nika.`
   - `Fact: Kept lambdas | nikaia test --project tests/compiler --filter lambda runs 165 tests and --filter kept 218, all green on 2026-12-27 at 8a07462b.`
