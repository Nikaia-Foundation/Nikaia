Result: done
Files: benches/perf.baseline crates/nikaia-compiler/src/bounds_proven.nika crates/nikaia-compiler/src/bounds_reasons.nika crates/nikaia-compiler/src/bounds_report.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/bounds_proven.rs crates/nikaia-compiler/src/lowered/bounds_reasons.rs crates/nikaia-compiler/src/lowered/bounds_report.rs crates/nikaia-compiler/src/nikaia.proofs
Commit: The --bounds report's reasons ask the function's index, not the whole body again for each site
Body: check.gate was no regression: perfgate's double count (fixed on develop by 7af09952b) read 2.06 G against an undoubled row; at 3a9d7f377 it counts 1,027,563,431, under both the row 1,030,274,712 and the old 1,361,648,687. check.chain had really grown 3.4 % (541,219,381, its old row halved, to 559,783,211) and its x86 row had been raised to follow. Its cost was in the report, not the walk: binding_reason and bound_in walked every statement of the function again for each checked site, quadratic in the statements. The per-function index of #3768 (now SiteIndex) also holds which statements have blocks and which names a let or for binds. check.chain now counts 505,379,362, 9.7 % less and 6.6 % under the halved old row; the x86 row is lowered to it. The aarch64 rows are untouched. WALK_VERSION 10.6 to 10.11 (y: the change proves the same; 10.7 to 10.10 are the prover queue's).
Fixes: #4580
Pushed: local 95c726f1b3fc9ddfdb864f16a0863cdd50f76efe
Tests: perfgate check.gate -0.23 %, check.chain +0.04 % on the lowered row, digests unchanged (callgrind-x86_64, release build of this change); check.drive +0.02 %, digest unchanged, counted on the same code before three whitespace-only hunks were taken out and WALK_VERSION was raised; check --bounds output identical between the saved binary of 3a9d7f377 and this change (before the WALK_VERSION raise) on 310 files with 5424 checked sites; nikaia test --filter bounds in tests/compiler 63 passed; lower-std at its fixpoint; clippy and cargo fmt green; pre-push green. No new test program: the output does not change, the row check.chain is what guards the cost
Gate: green
Deviation: No bisect between 5cc2e204a and develop: check.gate had not grown, and check.chain was brought back from its profile, so which commit added its 3.4 % is not known
Found: none
Needs: none
Changelog: `check --bounds` finds the reason of a checked site through an index built once per function; a function of 256 checked additions costs 10 % fewer instructions
Issue: wrong I7: the bounds walk commits are not the cause of check.gate's +51 %, perfgate summed callgrind's summary and totals lines; the 97 % in bounding_stmts is where the check spends its time, not growth
Comment: #4580 At 3a9d7f377 check.gate counts 1.028 G, under its row, so its +51 % was perfgate's double count. check.chain was 3.4 % over its halved old row and is now 6.6 % under it (505,379,362), with the x86 row lowered. Not covered: the prover lane's walk 13.0 is not on this tree; its 2144682416 for check.gate halves to about 1.072 G, 4 % over the row 1030274712, so that lane has to win this back before it lands.
Friction: nikaia fmt rewrote three match/if heads in bounds_reasons.nika that this change does not touch (#4100); taking them out by hand cost two extra lower-std runs
Disk freed: none; target/nikaia-project-tests 4.0G, 9.4G free on /
Reviewed: b8aa9c2fa4a45fc01d526be24b5bb3b531a8b2fe77a22dc5d605663731818c2a
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Supervisor: 2026-12-22: auto-accepted (Result/Deviation as written)
