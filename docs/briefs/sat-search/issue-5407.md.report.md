Result: done
Files: packages/logic-sound/nikaia.contracts packages/logic-sound/nikaia.lock packages/logic/competition/nikaia.contracts packages/logic/competition/nikaia.lock packages/logic/nikaia.contracts packages/logic/nikaia.derived packages/logic/nikaia.lock packages/logic/rod/nikaia.contracts packages/logic/rod/nikaia.lock packages/logic/src/sv_proof.nika packages/logic/src/sv_stream.nika packages/logic/src/sv_xor.nika packages/logic/tests/a_sat_proof_log_filled_while_the_file_is_read_is_checked.nika packages/logic/tests/a_sat_proof_log_filled_while_the_file_is_read_is_checked.stdout 
Commit: The SAT core checks its proof while a file is read only with the file's clauses at hand
Body: While the inputs are logged (SvStream.reading, set by stream_on), SvLog.add no longer replays a full log against an empty input list; the loader does it with the inputs, and stream_inputs_read, after the last XOR input, replays the rest and hands the log over to itself. The only streaming loader is sv_sat_xor_stream with xor_inputs; stream_rich starts after its loader and holds the query itself.
Fixes: #5407
Pushed: local 9375cfae5069bf3a04ed0e0ab4c4758880140643
Tests: new packages/logic/tests/a_sat_proof_log_filled_while_the_file_is_read_is_checked (units, units and an XOR; keep 1, 2, 3) passes; on the unfixed sources it fails with keep 1 and 2 (rejected at step 1: no clause 1; at step 0: no clause 0), while keep 3 passed there too. nikaia test of packages/logic: 219 passed. The issue's k.cnf with the rod: unsat for keep 100, 1, 2, 3. oddball-weighing/296fd43e with xor:budget=1000000000000,elim=0: unsat, 2011376 conflicts, 109 s. scripts/ledgers.nika --check on the committed tree: all current; scripts/workgate.nika: green, benches/work.baseline untouched. All with the compiler of HEAD c06eda3b83 (target/bins), not the pin (see Friction).
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: The SAT core no longer rejects its own refutation when the proof buffer fills while the file's clauses are still being read.
Issue: complete
Owner: none
Friction: the lane's pinned compiler target/pin/sat-search/nikaia (f0fa18f5, 449 compiler commits behind c06eda3b83) cannot build packages/logic as merged from develop: any nikaia test there ends in NK1343 (among them "cannot move out of self.rich as enum variant Some", sv_stream.nika SvStream.replay, and "expected LgDeferred"), and it rewrote nikaia.proofs by 5142 lines; the pin needs moving to the lane's HEAD, or the driver's short checks with it are red.
Disk freed: 2.8G in target/nikaia-project-tests, 21G free, 31 MB of scratch builds deleted
Reviewed: 331d6db38a2b5a4d7b86565779d8b4950e9ca56b7858198fd8320ebd63ace784
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx9Pf4981GzyDtY1XA
