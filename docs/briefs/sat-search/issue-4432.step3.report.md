Result: partial
Files: docs/solver-research.md packages/logic/nikaia.contracts packages/logic/nikaia.derived packages/logic/nikaia.lock packages/logic/nikaia.proofs packages/logic/src/sv_check.nika packages/logic/src/sv_gates.nika packages/logic/src/sv_inproc.nika packages/logic/src/sv_pb.nika packages/logic/src/sv_proof.nika packages/logic/src/sv_sat.nika packages/logic/src/sv_stream.nika
Commit: The SAT core analyses, checks and eliminates without copying clauses
Part: #4432
Changelog: The SAT core's conflict analysis, proof check and variable elimination read the clauses in place: 26 %, 19 % and 17 % fewer instructions on the three measured files, with the same search
Gate: green
Tests: packages/logic 220 passed, 0 failed; warnings and pre-push green (area tests solver_, prover_)
Reviewed: ec8622905269f66f8e6d58f092408081e3fa15272f4d793897e800a38635738e
Pushed: local 9344ccf4e656bc1c2067196462ad3c59e3170ee1
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx9Pf4981GzyDtY1XA
