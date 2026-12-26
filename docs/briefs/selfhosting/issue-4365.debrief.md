1. **Most cost:** My first fix used `a_place_of_a_lent_parameter`. It cost a full build cycle and had no effect: a lambda passed to a `std` method gets `without_mut == null` from `lambda_parameter` (check_notes.nika), so that test is false for its parameters. Next most costly: running `nikaia fmt` in write mode on check_core_leaves.nika rewrote old pre-#2976 hunks that weren't mine, and I had to revert them by hand.
2. **Looked up:**
   - how a `let`'s written type reaches a lambda (`lambda_expected`; nothing passes it through a method chain);
   - where NK1131 comes from for a tail (`check_core_lambda_parts_handed_back`) versus a `return` (`check_core_returns`);
   - `lent_reads` versus `lent_returns` in the emitter;
   - ADR-text-representation-v2 D2, which says `ref String` is only the C pointer.
3. **Checks run:** two lower-std/build cycles, the probe matrix, `test --known`, 12 filtered test runs (both settings), clippy, pre-push, and the `--only expectations` step. Wasted: the first cycle (wrong predicate) and the expectations step, which skips when nothing is staged.
4. **One change:** builder.md could say "never `nikaia fmt` a compiler `.nika` in place; check it on a scratch copy and keep only your hunks", and say that `pre-push --only expectations` needs staged files.
5. **What the issue lacked:**
   - `knowledge: Lowering | a lambda passed to a std method has no `without_mut`, so `a_place_of_a_lent_parameter` is false for its parameters; test with `frame_of`/`lent_here` instead.`
   - `rules-gap`: the issue didn't say whether text (`Vec[ref String]`) is in scope. It lowers to `&str` and needs its own decision.
   - `knowledge: Core | a `let`'s written type does not reach a method chain's closures; only `lambda_expected` carries it, for a bare lambda or a list literal.`
6. Fact: Core | `nikaia fmt` in write mode on check_core_leaves.nika rewrites old pre-#2976 hunks that aren't yours: run it on a scratch copy and keep only your hunks.
   Fact: Core | `pre-push.nika -- --only expectations` skips when nothing is staged, so run the touched tests instead.
   Fact: Lowering | `ref String` lowers to `&str`, so a lent read `&x.name` of a `String` field gives `&Text` and rustc refuses it (NK1343).
   Fact: Lowering | an identity `map(fn(u) { return u })` over a `Vec[ref U]` already fails on HEAD with NK1343 (`List<&&U>`); it is filed as a Found.
7. Fact: none
