1. **Cost:** the waits took the most time: one check script of 16m46s (tests, clippy, unproved) and `pre-push.nika` at 7m22s. After that came probing the neighbouring forms (loop, lambda, field, element), which ended as `Found:` and `Comment:` lines, not code.
2. **Looked up:** how `keeps`, `held_whole` and `held_copies` work together across `keeps.nika`, `check_keep_marks.nika`, `check_arguments.nika` and `check_takes.nika`; ADR-views-v5 D2 and D5; that #5529 and #5344 cover neighbouring forms (found late, by a GitHub search).
3. **Checks:** `lower-std` to the fixpoint, build, fmt, warnings, clippy, unproved, test filters `read_again`, `keep`, `handed`, `trait`, 127 `it` tests, pre-push.
   - **Wasted:** `units::keeps:: units::check::` matched 0 tests, since the modules are `keeps::`, `handed_over::` and so on. The `keep` filter ran twice because one test failed once; I did not look for the cause.
4. **One change:** have the brief list the open issues that name the same function or ledger column (here `held_whole`: #5529, #5344), so the run knows at the start which forms to include and which wait for a decision.
5. **Issue lacked:**
   - `rules-gap`: no pointer to open issues with the same cause; #5529 was fixed by the same change, #5344 holds the loop form.
   - `knowledge: Core | nikaia check on one file in tests/compiler/tests/known/ also reads its siblings and answers NK1148, so never write a .stderr from it.`
6. **Traps:**
   - Fact: Core | The `it` tests of the keeps and hand-over rules are `keeps:: handed_over:: lent_arguments:: views_kept:: traits:: tether_keep::`; `units::keeps::` matches nothing and still reports ok.
   - Fact: Core | many_lists_grown_together_keep_their_length_rules_through_a_recursive_method failed once with "the settings disagree" in a `--filter keep` run (2026-12-27) and passed alone and in a second `keep` run; cause unknown.
7. **Same work area:**
   - Fact: Keeps and hand-overs | `keeps_held_whole` (`keeps.nika`) settles `held_whole` over the whole package, `check_arguments_held_copy` (`check_arguments.nika`) sets the caller's copy and takes only a plain variable, and `check_takes.nika` writes NK2105 (b4fd6394, 2026-12-27).
   - Fact: Keeps and hand-overs | A loop, a lambda or a field handed to a function that only builds a value that stays is still refused (b4fd6394, 2026-12-27); whether to copy or lend is the open decision #5344 for the loop.
   - Fact: Keeps and hand-overs | `nikaia test --both-settings --project tests/compiler --filter keep` ran 377 tests, all ok in the second run (tree of b4fd6394, 2026-12-27).
