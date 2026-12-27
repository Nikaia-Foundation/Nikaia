1. **What cost the most:** the forms the issue didn't name. It named only the field. Once that worked, the argument form (`given("y")`) still emitted `Some("y")` and drew NK1343 from rustc. The cause: a lent `fs::Path?` parameter's want is `Nullable(view fs::Path)`, so `text_as_a_path` returns 1, not 0. Finding that took an extra build cycle, plus a temporary branch in `check_arguments.nika` that I added and then removed. One cycle was also lost to the interruption.
2. **What I looked up:** where `FactWrap` is decided (`check_wrap_for` in `check_overflow.nika`), where it is emitted (`emit_around_held`) and where it is kept (`check_function_wrap_tail`), and where mismatches are accepted (`expect_type`). I also confirmed that ADR-319 D2 and Part I 2.3 are the rules to cite. The brief could have named all four functions.
3. **Checks:**
   - Run: old/new probes per form, the `lower-std` cycle with its fixpoint, the new test under `--both-settings`, the 34 `*path*` tests, the fails-before run on `$NIKAIA_OLD`, `cargo fmt`, pre-push, and the commit dry run.
   - Wasted: the build carrying the temporary `check_arguments` branch.
4. **Change that would save the most:** a rule in builder.md that a wrap bug is probed in every slot form before the first build: field, argument (owned and lent), `let`, `return`, tail and assignment. That would have folded two cycles into one.
5. **What the issue lacked:**
   - `broke I7`: the issue's probe covered only the field form. The `let`, `return`, tail and assignment forms were refused on HEAD (NK1103, NK1104, NK1105), and the argument form drew NK1343. Nothing named them as tried or ruled out.
   - `knowledge: Lowering | a lent T? parameter's want is Nullable(view T), so a check on the inner type sees a view, not the owned type.`
6. Traps for the next builder:
   - `Fact: Core | an emitted-Rust slip is fastest to see with nikaia lower FILE.nika, which writes FILE.rs beside the file.`
   - `Fact: Lowering | text_as_a_path returns 1 (a view) for a lent fs::Path or fs::Path? parameter, so each new path wrap needs an owned and a view variant.`
7. Next in this work area:
   - `Fact: none`: the brief named no topic section, and I measured nothing.
   - What the next builder needs first: text into a path slot is decided in `check_wrap_for` (`check_overflow.nika`), written out in `emit_around_held` (`emit_exprs.nika`), and accepted in `expect_type` (`check_expect.nika`). The fix is commit dbed9fd2, 2026-11-21.
