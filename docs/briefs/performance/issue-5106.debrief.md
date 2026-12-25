1. **Cost:** two full build cycles took the most time. The second was needed because my first version also lent whole elements of owned lists to a tuple's view slot, which turned three clean NK1131 refusals into NK1343. I only probed that after building.
2. **Looked up:** where NK1131 is raised (`an_element_refused` in `check_takes.nika`, `check_core_a_lent_place_given_away` in `check_core_leaves.nika`), which callers pass which `to` text to `hands_over`, and ADR-312 D1 for handles.
3. **Checks:** 353 probes on the old and new binaries, both new tests, seven `--both-settings` filters, `it units::`, clippy, pre-push and `--known`; all needed ones were green.
   - Wasted: the 34 programs of one probe batch (`v`) mostly failed on an unrelated `[ref t]` argument, one batch did not run because of a wrong script path, and one command was blocked over an `rm` with variables.
4. **One change:** `builder.md` should say that a fix which newly accepts a program must be probed, before the first build, with the owner changed, dropped and returned under the view.
5. **Issue:**
   - `broke I7`: the cause was unknown, and only two shapes of the family were named.
   - `rules-gap`: it did not say that the same literal over an owned list already gives NK1131, which settles the "lent or refused" question.
   - `knowledge: Lowering and lower-std | hands_over (check_arm_leaves.nika) gets its sink as a text ("put into a list", "stored in ...", "passed to ..."), and an_element_refused in check_takes.nika decides NK1131 by that text.`
6. Traps:
   - `Fact: Probes | Run an ownership probe with the list owned (keep), lent (ref) and read through self, since the checker treats the three roots on different paths.`
   - `Fact: Probes | A String field filled only with literals is static text and copies, so fill it with f"a{1}" to see a move.`
   - `Fact: Lowering and lower-std | A view held in a tuple of an owned list is not tracked, so accepting a new view slot there can turn a clean refusal into NK1343.`
7. `Fact: none` (no topic section was named, and I measured no performance figure).
