1. **What cost the most:** wall time, not turns. I did three build cycles. One was needed only because my first fix lost to the engine's furthest-error rule. Another was needed because `toml.rs` (the compiler's own TOML reader uses `members`) changed in the second `lower-std`. The pre-push `expectations` step (976 tests) also ran past 10 minutes and was moved to the background.
2. **What I looked up:** the file path, because the issue named `crates/nikaia-std/src/compiler/emit_grammar.nika` and the file is `crates/nikaia-compiler/src/emit_grammar.nika`. I also had to find winnow-grammar's span syntax (`p @ name`), that `ErrorCore.offset` is public, and that a cut error is merged with the context's `furthest`, so the further offset wins.
3. **Checks:** I ran the probe on the old and new binaries, the `grammar_members` tests and the other `members` tests under both settings, the `lower-std` fixpoint, clippy and pre-push. None was wasted. Clippy on lowered code and the expectations step were the slow ones.
4. **One change that would have saved the most:** a facts line saying that a grammar error placed before the furthest point the parse reached loses unless `furthest` is cleared. That would have saved a whole cycle.
5. **What the issue lacked:**
   - `wrong I7`: the traced path `crates/nikaia-std/src/compiler/emit_grammar.nika` is stale; the file is `crates/nikaia-compiler/src/emit_grammar.nika` since #3660.
   - `rules-gap`: the issue did not say that `grammar_members_a_member_twice_fails.stdout` records the old columns and has to be re-recorded.
   - `knowledge: Core` | Changing `emit_grammar.nika`'s `members` output re-lowers `lowered/toml.rs`, so plan one more build for the fixpoint.
6. **Traps for the next builder:**
   - Fact: Core | A grammar action's cut error competes with `ctx.furthest` through `best_after_cut`, so an error moved back to an earlier offset needs `::winnow_grammar::Ctx::cx_mut(&mut input.state).furthest = None` first, or the list's end wins.
   - Fact: Core | Under the 600 s tool timeout, pre-push with compiler sources staged (the `expectations` step, about 976 tests) runs more than 10 minutes: start it with `run_in_background`.
7. **For the next builder in this area (grammar emitter):**
   - Fact: Grammar emitter | `members` rules are emitted in `emit_members_rules` (`crates/nikaia-compiler/src/emit_grammar.nika`, about line 2007). Since b65e7672 (2026-12-21) `_one`, `_more` and `_all` yield `(usize, piece)`, the key's start offset first.
   - Fact: Grammar emitter | An error at a chosen offset is emitted as `Diagnostics::from_parse_error` of a `ParseError::from_stream(input)` with `e.offset` set and `e.found = None`. Stream excerpts are computed from `e.offset` later, so they stay right.
