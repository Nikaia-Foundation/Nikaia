Result: done
Body: Closed as by design (ADR-prover-found-facts-v1 D2: "a value the compiler cannot bound stays checked where it is read"). Probe: `cd packages/logic && target/fast/nikaia check --bounds --bounds-trace 486 src/sv_sat.nika` (HEAD e5a823854, binary current) prints `goal c >= 0 && c < self.arena.len(): open`, 1 connected fact of 26, rules list no bound on `reason`'s values, so the issue's suspected cause holds (no rule on `reason`), but no found rule can exist: `SvSat.reason` holds `-1` on purpose for a decision or unassigned variable (`s.reason.push(-1)` line 198, `self.reason[v] = -1` in backtrack line 571 and in compaction line 887), so `reason.each() >= 0` is false as a field invariant. `c >= 0` at line 486 holds only by the CDCL first-UIP invariant (a literal of the current level met while `path > 0` is not the decision, so it has a reason), which is about the trail and `level`, not a bound on a list's values (D1/D2/D7/D15), and not a loop invariant of ADR-361 D5 (c is set from a list element, not stepped). The row `bounds_reasons.nika` `reason_set` prints for it ("a name the loop ... sets to a value that is not a step, for which no invariant was found (ADR-361 D5)") is correct. The 105-site count is a group of sites sorted by row, no defect by itself; only this site was named and checked.
Pushed: none
Tests: bounds trace of packages/logic/src/sv_sat.nika line 486 on target/fast/nikaia built from HEAD e5a823854 (1m48s), output as in Body; nothing changed, no test run
Gate: green
Deviation: To build item 3 (fix and test) not built: the site is checked by design, ADR-prover-found-facts-v1 D2
Found: none
Needs: none
Changelog: none
Issue: wrong I7: the suspected missing rule bounding `reason` by `arena.len()` could not prove the goal even if found, since `reason` holds -1 by design and the goal needs `c >= 0`; the issue named a 105-site group from one site, which docs/issues.md treats as no defect until a group's gate is read
Owner: none
Comment: none
Friction: `nikaia check --bounds --bounds-trace 486` from a package dir with no FILE stops at clap's usage line; the trace needs the file path (`src/sv_sat.nika`) even inside a package
Disk freed: none; target/nikaia-project-tests 1.2G, / 9.2G free, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-12-07: accepted; by design (ADR-prover-found-facts-v1 D2), issue closed not planned.
