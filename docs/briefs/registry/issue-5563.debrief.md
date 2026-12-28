1. **Cost:** The final round of 15 `nikaia test --filter` runs took 21 minutes. Two false starts also cost rebuilds: field peeling for `??` falsely refused `text_tiers.nika:5832`, and the lambda rule re-typed tail calls (NK1117 in the compiler's own sources).
2. **Looked up:** Which function owns each give-away rule (`an_element_refused`, `expect_kept_asked`, `a_safe_reach`, `views_a_temporary`). My context was compacted, so I can't list every earlier lookup.
3. **Checks:** I ran the `lower-std` fixpoint, touched tests, `--known`, `text_tiers::`, fmt, warnings, clippy, unproved and pre-push. Broad filters (`text`, `list`, `view`) overlapped the narrow ones and found no failures. I ran `nikaia fmt` last; it reindented one file and forced another `lower-std`.
4. **One change:** Have builder.md order `nikaia fmt` on changed `.nika` before the first cycle, and cap the touched-test filters at about five narrow ones.
5. **Issue lacked:**
   - `wrong I7`: the tier pass alone was not the cause; the give-away rules skipped a list without a name, and a safe reach off a temporary was typed as owned.
   - `broke I7`: the sibling forms (argument, field, assignment, `??`, match arm, lambda value) failed too and were not named.
   - `knowledge: Core | NK1131 for an element given away is decided in an_element_refused in check_takes.nika, NK1104 for a returned view of a temporary in views_a_temporary in text_tiers.nika.`
6. **Traps:**
   - Fact: Core | A new refusal in the checker also judges the compiler's own sources, so run the new binary's `lower-std` before the touched tests.
   - Fact: Core | `nikaia test --known` moves every known-defect test that now passes, including other issues' tests, so check `git status` after it.
   - Fact: Lowering | `nikaia fmt` can reindent lines you did not write in a file you changed, and those hunks appear in the commit review.
7. **Same area next:**
   - Fact: Views of temporaries | Key files are check_takes.nika, check_arm_leaves.nika, check_core_leaves.nika, check_fields.nika and text_tiers.nika; the tests are `a_part_of_a_calls_list_*`.
   - Fact: Views of temporaries | Six neighbouring shapes still gave NK1343 on 2026-12-26 at 1211c110; their probes are in the #5563 report's `Found:` lines.
   - Fact: Views of temporaries | `nikaia test --both-settings --project tests/compiler --filter view` ran 531 tests with 0 failures on 2026-12-26, on the build committed as 1211c110.
