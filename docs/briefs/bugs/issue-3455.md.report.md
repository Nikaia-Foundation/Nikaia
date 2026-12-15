Result: done
Files: none
Commit: none
Body: Already fixed on develop by "bounds: a call handed a read out of a pair rule's list asks its derived claims with the rule's instance at that read (ADR-prover-array-terms-v1 D4)" (ac7c0eae3, Part of #3386), which landed after the #3454 run's binary. Probe: the test two_lists_that_hold_each_others_positions_are_a_found_rule.nika with `lift` (the let form) and its call removed, so only `bump`'s inline `self.up(self.place[v])` calls `up`; `target/fast/nikaia check --bounds` (HEAD 3c6f86cad) gives `derived  up: 0 <= start, start <= self.heap.len(), start < self.heap.len(), proved at the calls on lines 28, 57` and `up`'s `self.heap[i]` proved, as ADR-prover-array-terms-v1 D4 expects. sv_sat: `check --bounds packages/logic/src/sv_sat.nika` gives `derived  heap_up: 0 <= start, start <= self.heap.len(), start < self.heap.len(), proved at the calls on lines 921, 946` (921 is bump_var's inline `self.heap_up(self.place[v])`), and heap_up's `self.heap[i]` (now line 965) proved. The existing test, rewritten in that same commit, pins it: its .asserts row `derived up: ... start < self.heap.len(), proved at the calls on lines 28, 35, 63` names the inline call on line 28, and its .bounds row 68 `self.heap[i] proved` would turn red if the inline form lost the claim. No new test, no commit.
Pushed: none
Tests: check --bounds on the inline-only probe and on packages/logic sv_sat.nika with target/fast/nikaia built at HEAD 3c6f86cad; both prove the site. The fails-before run is ac7c0eae3's own (its .bounds diff on the pinned test)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none; target/nikaia-project-tests 2.0G, / 5.9G free of 252G; no cache entry over 100 MB created
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwk9ubq9teP7QCErff
Supervisor: 2026-12-15: accepted; already fixed on develop by ac7c0eae3, issue closed by the supervisor with the report's probe
