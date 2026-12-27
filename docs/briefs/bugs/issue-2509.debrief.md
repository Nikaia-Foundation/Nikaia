1. **What cost the most time:** waiting. Clippy over all targets plus the NK1105 test loop took several minutes in the background. The build cycle itself was fast, because only one `.nika` file changed. Hardly any turns went into searching.
2. **What I looked up:** where the NK1105 assignment message comes from. Its text is reworded inside `expect_type` (`spoken_in`), so a grep for the printed words finds nothing. The acceptance that already existed was `a_view_copied_out` in `check_expect.nika`, called from `expect_kept`. Naming that function would have saved about four turns.
3. **Checks:**
   - **Useful:** the probe on HEAD, the old binary's `lower-std`, the build plus the fixpoint `lower-std`, the new test on both binaries, the negative probe with a `String` field, the NK1105 `.stderr` tests, pre-push and the commit dry run.
   - **Partly wasted:** clippy over all targets. The only Rust that changed was two lines of lowered output, but the rules require it.
   - **Mistake:** `before.txt` was saved after my edit rather than before. No harm came of it.
4. **Change that would save the most:** when an issue says "the `let` path accepts it", the issue should name the function that does the accepting. Here that is `a_view_copied_out` (reached through `expect_kept`).
5. **What the issue lacked:**
   - `broke I7`: the cause was marked "suspected" and then "cause unknown" in the same line; the check that settles it (does `expect_kept` call `a_view_copied_out`) was not given.
   - Otherwise complete: the probe, the expected result and the ADR (ADR-294 D9.1) were all there and correct.
6. **Traps for the next builder:**
   - Fact: Core | NK1105/NK1103 refusal text is rewritten by `spoken_in` inside `expect_type` (`check_expect.nika`), so grep for the template (`"You're assigning `{was}`"`), never for the printed words "a view of a".
   - Fact: Lowering and lower-std | a checker place that should accept a view of a value that copies calls `state.a_view_copied_out(world, found, want, value)`; it records `copied_views`, and the emitter then writes `*name` with no emitter change.
7. Fact: none
