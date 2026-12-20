Result: blocked
Pushed: none
Tests: `nikaia check --bounds packages/logic/src/sv_sat.nika` on HEAD 2f89a6546 (target/fast build): sv_sat 159 indexes 91 proved, 132 operations 82 proved; sites 345-347, 361, 369 read "a value a call returns, with no bound found against a length (D4, D8)", 391 "a value read out of a list, of which the walk knows no fact"; `--bounds-trace 345`: goal `v >= 0 && v < self.value.len()` open with facts `2 * shifted <= l, l <= 2 * shifted + 1` (the shift rule works) but nothing bounds `l`; the only derived claim of `assign` is `reason < 1152921504606846976`
Gate: green
Deviation: none
Found: none
Needs: supervisor decision: the 11 literal sites of group B need `l < 2 * self.value.len()` at the entry of `assign` (sv_sat.nika 343), and of its 7 callers 4 pass a literal read out of `self.arena` (`first` at 456, `blocker` at 415 from `watch_blocker`, filled from arena words in `watch` 326-333 and at 440, `learned.lits[0]` at 666/670 built by `analyze` from arena words, `ordered[0]` at 749/766). The arena mixes header words with literals (`attach` 309-312 pushes size, `glue << 2 | flag` and the log id before the literals), so no element rule `< 2 * activity.len()` can hold for it, and a check in `add_input` alone proves none of these calls. Options: (a) split the arena into a literal list (element rule `< 2 * activity.len()`, every write a literal from input checked once or a copy within the list) and a header list, a layout change touching attach/watch/propagate/analyze/reduce/compact/rewatch with a cache-locality cost to measure on the rod; (b) leave the 11 sites checked, sorted as "literal read from a mixed arena" (no decision gap in the walk); (c) one explicit guard in `assign`/`assign_unit` refusing a literal past the variables, which proves the five `assign` sites but only moves the check
Changelog: none
Issue: wrong I7: the supervisor's comment of 2026-11-22 says a literal check in `add_input` and the unit path makes the derived preconditions of `assign`/`assign_unit` hold; `assign` is also called with literals read from the arena (sv_sat.nika 415, 456, 670, 766), whose words include clause headers, so no input check reaches those calls; the sites 391 and 570-573 hang on a `trail` element rule whose only push (348) is `assign`'s `l`, so they fall with it
Comment: #1631 Run of 2026-12-06 built nothing: the literal check at `add_input` cannot prove the 11 group-B sites, because `assign` (sv_sat.nika 343) takes literals read out of the arena at 415 (via `watch_blocker`), 456, 670 and 766, and the arena holds header words (size, glue/flag, log id, `attach` 309-312) next to the literals, so no element bound can be stated for it. Proving the sites needs a literal-only arena list (layout change, cost to measure) or accepting them as checked; supervisor decision asked.
Friction: none
Disk freed: none; target/nikaia-project-tests 1.9G, / 38G free, no cache entry over 100 MB created in this run
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwk9ubq9teP7QCErff
Needs: #3420
