1. **Cost:** `lower-std` on `check_takes.nika`, 3 to 6 minutes per try. Four drafts were refused (about 12 minutes). One cycle of about 15 minutes was lost because my scripted edit silently matched nothing and I built without checking the diff.
2. **Looked up:** how the text tier pass and the checker share `kept_params_of`/`written_keeps_of`, that `CheckTaken.choices` is the branch outside a `match`, and ADR-views-v5 D34 and D5.
3. **Checks:** the probe matrix, known defects, about 20 test filters, yaml's tests, clippy, the fmt check, pre-push (expectations 1032 green) and a second `lower-std`. Wasted: one filter round with a wrong `--skip` (it ran nothing), and `cargo test --lib check_`, which matched 0 tests. The `nk1343` filter printed no result either.
4. **Change to builder.md:** "After a scripted edit, assert that each replacement matched and read `git diff` before `lower-std`; probe each new shape of compiler code as a small program first."
5. **Issue lacked:**
   - `broke I7`: only the path callee of another package was named; associated functions, methods, variants and text lists failed from the same cause.
   - `knowledge: Lowering and lower-std | A `for` over text is decided by `a_taking_text_walk`, which the tier pass and the checker both ask, so a change to one side only makes them disagree.`
6. **Traps:**
   - `Fact: Core | `nikaia test --bless` did not create a missing `.stderr`; create the file empty first, then bless.`
   - `Fact: Lowering and lower-std | `nikaia fmt` on `check_takes.nika` re-indents old broken `if` heads; `git merge-file` with the formatted HEAD as base and HEAD as the other side keeps only your hunks.`
   - `Fact: Probes | A record of views into a plain `items: ref Vec[..]` parameter is refused (NK2302); carry positions or call a helper per item.`
7. **Next builder, same area:**
   - `Fact: Views and last-use walks | Key files: `check_core_stmt_a_name_handed_whole` (check_core_stmt.nika), `a_name_handed_on` and `kept_params_of` (check_takes.nika), `TierBeside` (text_tiers_write.nika).`
   - `Fact: Views and last-use walks | Text handed to a keeper in another file or package still lends, since `kept_params_of` reads one file (2026-12-24, f000b79c).`
   - `Fact: Views and last-use walks | Measure with `nikaia test --filter for_takes` in tests/compiler: 8 passed (2026-12-24, tree of f000b79c).`
   - `Fact: Views and last-use walks | packages/yaml's `bounds` test failed on 3417c9aabb too; the new binary printed 109 operations, 84 proved, where 107, 83 is expected (2026-12-24).`
