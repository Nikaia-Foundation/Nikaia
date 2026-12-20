Result: done
Files: crates/nikaia-std/src/compiler/text_tiers.nika crates/nikaia-std/src/compiler/lowered/text_tiers.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/views_parameter_whole_and_cut.nika tests/compiler/tests/views_parameter_whole_and_cut.stdout tests/compiler/tests/views_view_result_as_argument.nika
Commit: A cut reads the parameter it cuts, so one handed back whole and cut stays lent
Body: traced: tier_expr (text_tiers.nika) walked a method receiver with read_here but counted the base of a cut `s[i..]` as a use, so lent_parameters saw uses != lent uses beside `return s`, did not lend s, and the callers' kinds made it EitherText (f(f(x)): rustc NK1343 on get(&EitherText)) or owned (an owned argument moved in: NK2302). Choice by ADR-views-3 D12: the parameter stays a view; a range cut's base is now read as `s.trim()`'s receiver is. Both forms (`if .. { return s }` and `?? return s`), f(f(..)), a literal, an owned argument and a `pub fn` now compile; views_view_result_as_argument has its `?? return s` back.
Fixes: #2321
Tests: new views_parameter_whole_and_cut failed on the unfixed binary (NK1343 x4), green now; tests/compiler --both-settings filters views_ (52), keep_ (18), text (167) all ok; it text_tiers:: views (142) ok; lower-std fixpoint clean; pre-push green
Gate: green
Deviation: the issue's probe and expected output are wrong: its `return s[(i ?? 0)..]` is refused by NK1214 (and NK1216 warns), and after(after("hello")) prints `llo`, not `lo`; the test uses the statement form `let i = s.find("l"); if i == null { return s }; return s[i..]` and `?? return s`, printing llo
Found: none
Needs: none
Changelog: A `String` parameter handed back whole on one path and cut on another (`return s` beside `return s[i..]`) is lent on both, as beside `s.trim()`; it no longer fails in rustc (NK1343) or with NK2302.
Issue: broke I5: the probe does not compile for an unrelated reason (NK1214 on `s[(i ?? 0)..]`) and the expected `lo` is not what the program prints (`llo`); wrong I7: the cause was not the emitter's slice of an EitherText but the text-tier pass not lending the parameter (tier_expr counted a cut's base as a use)
Owner: none
Friction: none
Disk freed: none (target/nikaia-project-tests 2.2G, / 12G free, no new entry over 100 MB)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Reviewed: 52c5e03bd3faaf2b0792560e91cce0439cd48f52ac272b00f71d9673d49260d0
Pushed: local f5e211a7dd06c716d8cfe7f98e56ee37cb15b7f5
Supervisor: 2026-11-19: auto-accepted (Result/Deviation as written)
