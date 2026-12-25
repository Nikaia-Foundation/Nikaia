1. **Most cost:** finding which reads of an untyped `null` say nothing about its type (`== null`, print, `a = null`, alias, `match`, tuple part, hull). Next were the first build's false refusal of `P { a }`, and undoing `nikaia fmt`'s changes to lines I hadn't touched in three files.
2. **Looked up:** how NK1153's mark works (`flow.empty_lists`, cleared by a name read, asked at the function's end), and that ADR-278 D4 and Part I 2.3 said the opposite of the issue.
3. **Checks:** two fast builds, `lower-std` to its fixpoint, clippy, `cargo fmt`, `nikaia test` filters (`null`, `empty_`, `nothing_`, `tuple`), 79 `it` tests, `warnings` and pre-push. Partly wasted: the 131 `tuple` tests, and an `it` filter `adr` that also matched unrelated `adr353` tests. The two new tests failed on the old compiler, as they should.
4. **One change:** have the brief name the twin mechanism ("reuse NK1153's mark, `empty_lists` in `check_core_stmt.nika`") and list the reads that say no type.
5. **Issue lacked:**
   - `rules-gap`: ADR-278 D4 and Part I 2.3 contradicted the expected refusal, and the issue didn't say so.
   - `rules-gap`: it duplicates #4888, which was still open.
   - `knowledge: Core | A refusal's expected .stderr ends with the trailer line "1 type error"; without it a known defect never counts as passing.`
6. **Traps:**
   - Fact: Core | `nikaia fmt` re-indents untouched lines in `check_core_leaves.nika`, `check_core_ops.nika` and `check_core_stmt.nika`, so format a scratch copy and carry over only your own hunks.
   - Fact: Core | `nikaia test --bless` writes a `.stderr` only if the file already exists, so create an empty one first.
   - Fact: Core | `nikaia run` or `check` on a file under `tests/compiler/tests` runs in the project's context; use `nikaia test --project tests/compiler --filter NAME`.
7. **Next builder, same area** (new section, Untyped empty values):
   - Fact: Untyped empty values | The marks are `empty_lists`, `empty_maps`, `empty_nulls` and `empty_hulls` in `check_flow.nika`, keyed by the `let`'s start byte; `check_core_stmt.nika` sets them and `an_empty_list_with_no_element_type` in `check_buildtime.nika` reports them.
   - Fact: Untyped empty values | A read that says no type must put the mark back after `check_core_expr`; `check_core_stmt_an_untyped_null` finds it for `null`, and lists lack this for alias, `a = []` and `a == []` (still NK1343, 2026-12-25, 562a141a).
   - Fact: Untyped empty values | Measure with `target/fast/nikaia test --both-settings --project tests/compiler --filter null`: 74 passed (2026-12-25, tree committed as 562a141a).
