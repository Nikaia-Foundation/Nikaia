1. **Most time:** the cycle (`lower-std`, build, `lower-std`), about 10 minutes of waiting. Finding and fixing the bug took only a few turns, because the issue named the right file and line.
2. **Looked up:** the helper that tests for a text view (`a_plain_str_view` in `check_exprs.nika`) and how the emitter uses `owned_catches` (`emit_core_flow.nika` ~1292). One grep found both; the brief could have named the helper.
3. **Checks run:**
   - the probe on `$NIKAIA_OLD`, and the new test on it (fails before);
   - one cycle;
   - the new test with `--both-settings`;
   - `tests/compiler --filter catch`;
   - the 5 other NK1103 `.stderr` tests;
   - `it -- catch`;
   - pre-push.

   None was wasted. The `it -- catch` run probably repeated what the program tests already showed.
4. **One change:** say in builder.md that a checker-only change to a `check_*.nika` needs no fixpoint rebuild when the second `lower-std` leaves `lowered/` as the first wrote it. I hesitated over whether to build again.
5. **What the issue lacked:** `complete`. It had the probe, the expected output with its ADR and Part I section, the suspected cause with its line range, and the check that settles it. The suspicion was right.
6. Fact: Core | A guarded value whose type is a view of text is `ref String` in messages, but in the checker it is `Ty::Named { name: "str", view: true }`; test it with `a_plain_str_view` (`check_exprs.nika`), not with `name == "String"`.
7. Fact: none
