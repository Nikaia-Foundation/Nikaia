Result: done
Body: Already fixed on develop by 6c9cb72e7 "bounds: a fact on an element the goal reads is as near as the goal's own names (ADR-prover-array-terms-v1 D1, D7)" (Fixes #3386). That commit landed after #3461's D9 commit 21107f7e5, so the Found came from a tree that did not have the fix yet. Cause, traced there: heap_insert lost the pair rule because bounding_nearest left out the derived claim `self.place[v] < 0` once the body held more than 32 facts. It was not lost in rules_holding. Probe on HEAD 7651ee29d with target/fast/nikaia: `nikaia check --bounds --bounds-trace 916 packages/logic/src/sv_sat.nika`. Its rules include `SvSat: pair heap place`. Line 965 (the issue's 960, since moved) `self.heap[i]` is proved. The derived claims are `heap_up: 0 <= start, start <= self.heap.len(), start < self.heap.len(), proved at the calls on lines 921, 946` and `heap_insert: ... self.place[v] < 0, proved at the calls on lines 209, 579`. ADR-prover-array-terms-v1 D3, D4 and section 5 expect exactly this. The fixing commit's test, tests/compiler/tests/a_derived_claim_on_an_element_is_taken_among_many_facts, already pins the same heap shape: up's `self.heap[i]` is proved, and `derived up: ... start < self.heap.len()` is listed. So no new test and no commit.
Pushed: none
Tests: the probe above on HEAD (proved); no build, no commit
Gate: green
Deviation: To build item 3 not built: no fix is needed and no new test was added, because a test from the fixing commit already pins the site
Found: none
Needs: none
Changelog: none
Issue: complete
Comment: #3467 Already fixed by 6c9cb72e7 (bounds: a fact on an element the goal reads is as near as the goal's own names, Fixes #3386), which landed after #3461's run. On HEAD 7651ee29d, sv_sat.nika 965 `self.heap[i]` is proved, the rule `pair heap place` is listed, and heap_up derives `start < self.heap.len()` from the calls on 921 and 946. The test a_derived_claim_on_an_element_is_taken_among_many_facts pins it. Close as fixed.
Friction: none
Disk freed: none (target/nikaia-project-tests 2.0G; / 7.3G free; no new cache entry over 100 MB)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-12-15: accepted; #3467 closed as already fixed
