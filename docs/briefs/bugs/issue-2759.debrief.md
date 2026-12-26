1. **Most cost:** tracing the path from the checker to the emitter. That meant `the_compiler_writes_the_reference`, then `a_name_that_is_lent`, then `lent_args`, then the `.as_ref()` emit in `emit_core_args`. Only then did I see that a `let`-bound local is never `lent`. Next came one NK2105 slip (`bound` used again after `??`), and a probe that printed a false "3" because I cut it with `tail -4`.
2. **Looked up:** where nullable-view arguments get `.as_ref()` (`check_references.nika`, `emit_core_args.nika`); where `let` and tuple-let bind locals (`check_core_stmt_let`, `tuple_let` in `check_binds.nika`); and the `value_leaves` helper in `check_arm_leaves.nika`.
3. **Checks run:**
   - the issue's probe and 4 variants, on the old and the new binary;
   - the lower-std cycle and its fixpoint;
   - the new test with `--both-settings`, and the same test on the unfixed binary (3 NK1343 errors);
   - `--filter` runs `nullable`, `lent` and `tuple_let` (27, 146 and 3 passed);
   - fmt, clippy, pre-push.

   None was wasted, except the time lost to the badly cut probe.
4. **Change that would save the most:** a builder-facts line on how a lent binding reaches the `.as_ref()` emit: `CheckLocal.lent`, then `a_name_that_is_lent`, then `facts.lent_args`, then `emit_core_args`. With it, the trace would have taken a few turns.
5. **What the issue lacked:**
   - `wrong I7`: the suspected cause pointed at the tuple-destructuring `let`. The single `let ret = match …` fails the same way, so the cause is that no `let`-bound local is ever `lent`.
   - `broke I7`: it named no check that would settle the cause.
   - `knowledge: Lowering | a pattern binding over a ref subject is &Option<T>, and only CheckLocal.lent makes a ref T? argument emit .as_ref()`.
6. Traps the next builder will meet:
   - Fact: Core | `scripts/probe.nika` refuses a probe file in the scratchpad ("not a relative path below the working directory"), so run it with `target/fast/nikaia run <abs path>`.
   - Fact: Lowering | A local bound by `let` (plain or tuple) from a lent arm binding is `lent` only through `leaves_hand_on_lent_names` (`check_arm_leaves.nika`, #2759); a new binding form needs the same check, or a `ref T?` call draws rustc `expected Option<&T>, found &Option<T>`.
7. Fact: none
