Result: done
Files: none
Commit: none
Body: Nothing left to build. The shift, xor, quotient and heap shapes (caf60b0d8) and the element bound kept across truncate (899735f29) are on develop, with their three tests. Site 809 moved to #2777 (closed). #3420 (closed, 2bb9b4c01) decided option (b): the clause arena stays one list, so the 11 group-B literal sites stay checked on purpose. `check --bounds packages/logic/src/sv_sat.nika` at 09d7e93fb, 2026-12-12: 159 indexes, 94 proved. Group G is all proved: heap_up 965/968/972/976, heap_down 982/989/990/995/999/1003. Group B, still checked by the #3420 decision (lines moved +5): 350-352 value/level/reason[v], 366 unit[v], 374 value[v], 575-578 value/reason/phase/place[v], plus propagate's trail[self.head] at 391 (field floor, ADR-369 D4).
Fixes: none
Pushed: none
Tests: a_heap_parent_lies_below_its_child, a_shift_a_flip_and_a_quotient_are_numbers_the_walk_bounds and a_value_read_before_a_truncate_keeps_its_element_bound each pass (target/fast/nikaia test --filter, tests/compiler); check --bounds sv_sat.nika as in Body
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: broke I9: the issue has no Done when for the case #3420 then decided (the literal sites stay checked), and its line numbers are stale (+5 since the #3420 header comment)
Owner: none
Comment: #1631 Run of 2026-12-12: nothing left to build, and no commit can carry Fixes #1631, so please close it by hand. Group G (heap_up/heap_down) is proved at 09d7e93fb. 809 went to #2777 (closed). The 11 group-B literal sites (now sv_sat.nika 350-352, 366, 374, 575-578, 391) stay checked by #3420's decision (b), a literal read from a mixed arena (2bb9b4c01).
Friction: none
Disk freed: none (target/nikaia-project-tests 1.1G, / 37G free, no new cache entry over 100 MB)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwk9ubq9teP7QCErff
Supervisor: accepted 2026-12-12. Nothing left to build: group G proved, 809 done under #2777, the group-B literal sites stay checked by #3420's decision (b). #1631 closed by hand.
