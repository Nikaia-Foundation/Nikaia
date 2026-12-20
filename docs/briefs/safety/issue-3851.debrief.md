1. **Most turns:** `nikaia fmt` reindented multi-line `if` conditions in five files that were already formatted. I reverted those hunks with a script, but in `project_check_races` the `-U0` reverse-apply misplaced two hunks, so I restored them by hand. After that, the cost was finding the `--trust` assembly in `project.rs` (`explain_report("trust")`, built per unit).
2. **Looked up:** where every pointer operation passes (`check_doors` `a_pointer_operation_outside_unsafe`), how `raw_sinks_allow_key` and `project_settings_allowed` take the `NAME:key` word, `render_allowed` in `trust.nika`, and `line_column` in `render.nika`. The brief could have named all five.
3. **Checks run:**
   - the gap probe on `$NIKAIA_OLD`, and the new test on the unfixed compiler (it failed)
   - 12 `--both-settings` filters
   - `--lib project::`, clippy, fmt, the lower-std fixpoint, and `pre-push` twice
   - Wasted: the second `pre-push` after only the report changed, and a few overlapping filters (`raw_` already covers `raw_sink`).
4. **One change:** builder.md should say that `nikaia fmt` on a touched `.nika` may reformat untouched `&&` continuations. It should say to run it once and revert those hunks by hand, never with `-U0` reverse patches.
5. **The issue:**
   - `knowledge: Lowering | a ProjectCheckHost trait method needs its Rust impl in crates/nikaia/src/project.rs CheckHost, its only implementor, or the build fails.`
   - `rules-gap`: the issue did not say whether the application's own `[allow]` or a bare `--allow=unsafe-pointers` should be refused or ignored. I chose refusal from the D10 text.
6. Facts for the next builder:
   - `Fact: Core | nikaia fmt reindents multi-line if conditions (&& lines) in files that were already formatted; revert those hunks before committing.`
   - `Fact: Lowering | CheckState.facts survives check_against in the Rust CheckHost (self.facts.borrow()), so a new walk fact reaches project_check through one hand-through host method.`
7. Facts for the same work area:
   - `Fact: Unsafe and pointers | NK1309 for dependencies is decided in project_check.nika project_check_pointers_admitted; the facts are in check_facts.nika pointer_operations; the --trust lines come from pointer_operations_report (commit 557579d9, 2026-12-15).`
   - `Fact: Unsafe and pointers | the test is tests/compiler/tests/a_library_pointer_code_builds_only_where_the_application_admits_it.nika; the filters pointer (33), unsafe (19) and raw_ (67) were green on 557579d9, 2026-12-15.`
