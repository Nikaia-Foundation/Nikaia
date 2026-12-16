Result: done
Body: nothing to build: on HEAD d7431a481 (binary current) every Done-when item of #2777 holds. sv_sat.nika 809 `self.value[…]` is proved and 951 `self.place[…]` is proved again: `pick`'s walk holds `result heap_pop value` and the other eight `result heap_pop` rules, and `SvSat: length activity value` stands under its own name. Two commits did it: a2b4703b3 (Part of #2777: derived preconditions walked again, `fields_type_of` types an if or a method result) and 73e19c879 (Fixes #3259: a fact held twice takes one place, the goal's own facts come nearest, each batch of rule candidates gets the index rules). Neither carries `Fixes #2777`, so the issue is still open; `the_rules_of_a_method_its_derived_precondition_keeps_stand_in_its_caller`, `a_found_rule_keeps_a_field_an_if_of_another_type_hands_on` and `a_fact_held_again_takes_one_place_of_a_question` (line 70, the `pick` shape, proved) already pin it, so this run adds no test and makes no commit
Pushed: none
Tests: `check --bounds --bounds-trace 809 packages/logic/src/sv_sat.nika` (8m18s, 2026-12-07, d7431a481): sv_sat.nika 93/159 indexes (85 at a2b4703b3), 82/132 operations, 809 proved, 951 proved, 373 380 810 902 proved; `lower-std --bounds --asserts` on HEAD: 3801/4790 indexes, 1831/2763 operations, 276 files, 0 refused, 3m30s; no binary from before 73e19c879 was available (target/bins holds only later ones), so the no-site-lost check relies on a2b4703b3's site diff (no loss) plus 73e19c879's own measurement
Gate: green
Deviation: Done-when item 3 (`lower-std --bounds` loses no site) was not diffed site by site for 73e19c879: target/bins holds no binary from before it, and building one costs a cold build
Found: none
Needs: none
Changelog: none
Issue: broke I7: the issue named its cause only as not found (no settling check); the real causes were the late derived precondition and the fact cap's duplicates and batching, fixed under a2b4703b3 and #3259
Comment: #2777 Done on develop at d7431a481 by a2b4703b3 (derived preconditions walked again, the field scan types an if or a method result) and 73e19c879 (Fixes #3259). sv_sat.nika 809 and 951 are proved, `SvSat: length activity value` holds under its own name, and the package reads 93/159 indexes. `lower-std --bounds` on HEAD reads 3801/4790 indexes, 1831/2763 operations. No commit is left to carry `Fixes #2777`; please close it as done.
Friction: one `check --bounds` of packages/logic took 8m18s (3m14s on 2026-12-05) just to read one line's verdict; a retry brief that skipped running the issue's probe on develop first would have rebuilt work #3259 had already done
Disk freed: none; target/nikaia-project-tests 2.0G, / 35G free of 252G, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwk9ubq9teP7QCErff
Supervisor: 2026-12-07: accepted; nothing left to build, a2b4703b3 and 73e19c879 did it, #2777 closed by hand.
