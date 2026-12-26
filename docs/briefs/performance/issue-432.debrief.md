1. **Most time:** the re-proving `lower-std` after I changed `bounds_walk.nika`, about 30 minutes of wall time. I also lost a few turns to waits I should not have run (a `sleep`, and a `pgrep` loop in the background).
2. **Looked up:**
   - Where the `ensures_each` names are read back (`bm_each` in `bounds_matched.nika`).
   - How `bounding_for` builds `turn_facts`.
   - The ADR-361 D13 turn bound.
   - Where ADR-367 D4's length dispatch would go (`emit_core_calls.nika:792`, `emit_core_leaves.nika:566`).
   - How a test's `.bounds` file is compared (`project_tests_bounds_report` cuts the header before " - written without").
3. **Checks run:**
   - Old binary `--bounds` probe (needed).
   - One cycle: lower-std, build, lower-std; the fixpoint held.
   - The new test on the old binary (it FAILED there) and on the new one.
   - Test filters bound, found and each.
   - Clippy and pre-push.
   - Lowering `scan.nika`.

   Wasted:
   - The `check --bounds tests/X.nika` run inside the project, which also reported every `src` file.
   - The first `--bless`, which wrote no `.bounds` file.
   - Pre-push before staging, so it judged an empty stage.
4. **One change:** builder.md should state that a test's `.bounds` is written by hand: run `check --bounds` on a scratch copy outside the project, then cut the header before " - written without". `--bless` does not write it.
5. **What the issue lacked:**
   - `broke I8`: no *Done when*.
   - `broke I9`: the *To build* steps are spread over the comments, not in the body.
   - `rules-gap`: no rule says how far D4 goes per run, so whether D4 fits one run had to be judged.
   - `knowledge: Bounds | ensures_each conditions may name only the parameters, the options, self.len() and item (and now turn), the names bm_each inserts`
6. **Traps:**
   - `Fact: Core | nikaia test --bless writes .stdout only; a .bounds file is written by hand, from check --bounds on a copy outside the project, with the header cut before " - written without".`
   - `Fact: Core | nikaia lower of a bench file writes scan.rs, nikaia.contracts and nikaia.derived beside it; delete them before committing.`
