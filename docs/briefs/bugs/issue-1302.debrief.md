1. **Most turns or time:** tracing the cause before the summary. I had to work out how `??` lowers (`index::or` plus `.into()`, and the `Or` impls that leave T open for `Option<&R>` when R copies), and then find the second, separate cause in the comment's typed-`let` shape (`map_views` in check_core_stmt). Waiting on build and `lower-std` cycles came next.
2. **Looked up:** where `??` is checked and emitted (`check_core_ops_coalesce`, `emit_core_coalesce`), that the #1841 `word_fallbacks` fact already exists, what `a_package_copy` is, and that packages/logic is lowered by `lower-std`. `nikaia check` takes a file, not a package directory.
3. **Checks run:** the probes, the new test on the new and the unfixed binary, `--filter coalesce` and `--filter fallback`, the logic package tests, the `lower-std` fixpoint, pre-push. Wasted: `--filter fallback` gave the same 29 as `coalesce`, so it seems to add nothing, and one `nikaia check packages/logic` call, which only printed its usage.
4. **One change:** the Core facts should say "`??` lowers to `index::or(left, || fb.into())`; a fallback written bare is the `word_fallbacks` fact (check_core_ops_coalesce)". That would have skipped most of the trace.
5. **What the issue lacked:**
   - `broke I7`: the cause was not given, not even as suspected (`.into()` beside `Option<&R>`).
   - `rules-gap`: the second shape was only in a comment and had a different cause (map-view typing of a typed `let`). No rule asks an issue to say whether its shapes share one cause.
   - `knowledge: Lowering | packages/logic lowers through lower-std into lowered/logic/, and its tests run with nikaia test --project packages/logic.`
6. **Facts for the next builder:**
   - `Fact: Lowering | A change to how a fallback is emitted re-lowers files all over std and packages (here 20 files, runtime/lowered among them), so commit.nika's file list must take every changed lowered file from git status.`
   - `Fact: Core | nikaia check takes one FILE; a package is checked through lower-std (lowered ones) or nikaia test --project DIR.`
