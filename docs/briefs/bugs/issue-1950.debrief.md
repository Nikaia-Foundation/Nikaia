1. **Most cost:** tracing which function produced the refusal. The message text "whose parts are views" is assembled at runtime, so grepping for it found nothing. I then had to find why the lone `return ("a", 1)` passes, which is `tuple_literal` via `check_core_literal_by_use`. My first probe batch was also wasted: it called a relative `target/fast/nikaia` from the scratchpad directory and got exit 127.
2. **Looked up:** where a `return` reaches `expect_kept_asked` (`check_core_leaves.nika`); the arm join (`check_core_flow_meet` → `arms_meet_with_holes`); and `text_literal`/`tuple_literal` in `check_texts.nika`. The brief named only "check_*".
3. **Checks run:**
   - the probe matrix on the old and new binaries;
   - the new test, run on `$NIKAIA_OLD` first so it failed there;
   - the cycle and a fixpoint rebuild;
   - `tests/compiler` filtered by tuple, arm and literal;
   - pre-push.

   The fixpoint rebuild was probably unneeded: the second `lower-std` had already left the lowered files unchanged.
4. **One change:** give builder.md a facts line on how arms are judged: arms that don't join are asked one by one in `expect_kept_asked`, and the only literal builders there are `text_literal`/`tuple_literal`. That would have saved about 8 turns.
5. **Issue judged against docs/issues.md:**
   - `wrong I7`: the issue suspected "tuple unification of match arms". The unification refuses the join on purpose. The fault was in the arm-by-arm check, `expect_kept_asked`, which never built a tuple literal's text parts.
   - `knowledge: Checker and views | NK1104 for a choice whose arms don't meet comes from expect_kept_asked (check_arm_leaves.nika), which asks each arm with only the literal builders it calls.`
6. **Traps:**
   - `Fact: Checker and views | A literal built by use (text, tuple, list, array) goes through check_core_literal_by_use for a whole value, but expect_kept_asked asks arms that don't meet itself, so a new literal builder must be added in both places.`
   - `Fact: Core | NK refusal messages are put together at runtime (spoken, "whose parts are views"), so grep the fixed message head (e.g. "You're returning") or the NK code, not the rendered phrase.`
7. `Fact: none`
