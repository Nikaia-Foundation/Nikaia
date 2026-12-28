1. **Cost:** waiting. I ran three build cycles (about 5 minutes each) and two check rounds (about 15 and 8 minutes, mostly pre-push's `expectations`, 1253 tests). My first probe matrix was also wasted: its shared preamble held the defect itself, so every shape failed.
2. **Looked up:** that `check_overflow_widens_inside` already answers "a plain part where a `T?` part is wanted"; what types the checker gives `[1]`, `[null]` and `[s]`; and the bodies of #5105 and #5106, read with `gh api`.
3. **Checks:** clippy, fmt, unproved, pre-push, four test filters, and both known defects on the old and new binary. The four filters mostly repeated `expectations`. The second build cycle was avoidable: the list-beside-array shape was missing from my first matrix.
4. **One change:** have the brief say "write the neighbour shapes (array, view, tuple, map, generic, `contains`) into the matrix before the first build, and run an empty `main` with the preamble first".
5. **Issue:**
   - `knowledge: Core | check_overflow_widens_inside (check_overflow.nika) tells whether two types differ only by a plain part beside a T? part, at any depth.`
   - Otherwise `complete`: the probe, the expected result and the suspected cause were all right.
6. **Traps:**
   - `Fact: Probes | Run a probe matrix's shared preamble with an empty main first, since a helper function that holds the defect makes every shape fail.`
   - `Fact: Lowering and lower-std | Ty::OpenInteger counts as is_open but not as is_unknown, so a rule that skips values of no known type asks is_unknown, or a written number slips through to NK1343.`
   - `Fact: Core | After pre-push, unstage with git restore --staged and the paths by name, since a moved known defect's deletions stayed staged after a restore fed from git diff --cached --name-only.`
7. **Next builder:**
   - `Fact: Comparisons of T? | Key files are check_refusals.nika (a_maybe_compared_with_a_value), check_core_ops.nika (check_core_ops_equal, check_core_ops_contained_parts) and check_overflow.nika.`
   - `Fact: Comparisons of T? | Still NK1343 on 2026-12-26 at 2eaf5d3e: a list literal for Array[T?, N] or ref Array[T?], [(a, 1)].contains((1, 1)), [[a]].contains([1]) or of a named list, and [null] == [null].`
