1. **What cost the most.** First, a rustc error in my own lowered code: `else_branch ?? then_branch` over a pattern-bound `&Option<Block>` needed `Copy`. Tracing it and adding the `Or<&T>` impl cost a full build-and-lower-std cycle. Second, the failing-before check: the old binary "passed" both tests at first, because it reads std from the edited checkout.
2. **What I looked up.** How `state.discarded` is set and read (non-last statements, arms, catch). That NK1245 depends on the `if`/`match` id not being marked. How `??` lowers (`index::or` / `Or<T>`). A pointer to `check_core_stmt_body_discarded` would have saved most of it.
3. **Checks.** Useful: the probe matrix (shapes p1, a–h, q) on old and new binary; the cycle and its fixpoint; `nikaia test --both-settings` on the two tests; nikaia-std `index::` unit tests; clippy; fmt; pre-push. Wasted: the first failing-before run without `NIKAIA_SYSROOT`, which proved nothing.
4. **One change.** builder.md should say how to show a test fails before the fix: the old binary plus `NIKAIA_SYSROOT` pointing at a `git archive HEAD crates` copy. Stashing is forbidden, and the binary reads std from the checkout.
5. **What the issue lacked.**
   - `rules-gap`: the issue named one shape (tail literal). The other shapes where an unused value dies were left to the builder: statement, arm, tail call, field receiver, argument. Two of them (receiver, argument) remain as Found lines.
   - `knowledge: Lowering | a `??` whose left side is a pattern-bound `&Option<T>` with a view fallback needed an `Or<&T>` impl in index.rs; before it, rustc refused it for a T that does not copy.`
6. **Traps for the next builder:**
   - `Fact: Core | target/fast/nikaia and $NIKAIA_OLD read std from the checkout, so a failing-before check needs NIKAIA_SYSROOT pointing at a git-archive copy of HEAD's crates/.`
   - `Fact: Core | nikaia test --bless does not create a missing .stderr/.stdout; create the empty file first.`
   - `Fact: Lowering | marking an `if`/`match` id in state.discarded silences NK1245 (arms that disagree); mark only the made values at its leaves.`
7. **Work area.**
   - `Fact: Cleanup and settle points | NK2202 for made values sits in check_crossings_a_value_with_a_cleanup_made (check_crossings.nika) and only refuses ids in state.discarded; unused tails are marked by check_core_stmt_tail_unused (check_core_stmt.nika), called from check_function.nika when the function returns nothing (2026-11-28, 8d79430a).`
   - `Fact: Cleanup and settle points | still open as Found lines (2026-11-28, 8d79430a): a temporary used as a field receiver and a temporary passed to a parameter that does not keep it are never marked, so they still panic at run time.`
