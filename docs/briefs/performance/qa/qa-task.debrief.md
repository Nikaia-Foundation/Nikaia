1. **Cost:** little. The most time went into the pre-push run (about 2 minutes of clippy), the 600-voter logic test (28 s) and finding why `nikaia.proofs` had no entry.
2. **Lookups:** `check --bounds` needs a FILE argument. That `..` includes its end is in Core. The fixtures are in `proofs_file.rs`. The `derived ... proved at the calls` line explained both proof failures.
3. **Checks:** `proofs_file::` and `range_spelling::` (10/10), the changed logic test, fmt, clippy and pre-push all ran and were useful. The `check --overflow` try was wasted, since no such flag exists. I did not rerun the whole `it` suite, and I did not identify which unpushed commit made the walk prove `n + 1`.
4. **One change:** have `qa-input.txt` name, for each failing test, the unpushed commits that touch what it exercises.
5. **Missing from the brief:**
   - `rules-gap`: no rule asks for the likely culprit commit per red test.
   - `knowledge: Core | A test that needs a solver question cannot use arithmetic on a literal-called function, because the walk derives the precondition from its callers.`
6. **Traps:**
   - `Fact: Core | A new .nika under packages/*/tests must write loop ranges with ..<, or range_spelling::no_nika_source_in_the_tree_was_left_on_the_old_meaning fails, and the package's own run does not show it.`
   - `Fact: Core | A function called only with literals gets a derived precondition (nikaia check --bounds FILE shows "derived ... proved at the calls"), so its arithmetic writes no nikaia.proofs entry.`
7. `Fact: none`
