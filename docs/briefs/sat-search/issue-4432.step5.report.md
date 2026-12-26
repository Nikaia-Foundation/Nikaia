Result: partial
Files: docs/solver-research.md packages/logic/nikaia.contracts packages/logic/nikaia.derived packages/logic/nikaia.lock packages/logic/nikaia.proofs packages/logic/src/sv_sat.nika
Commit: The SAT core propagates its whole trail in one loop
Part: #4432
Changelog: The SAT core's propagation loop takes 8 to 13 % fewer instructions, with the same search; on two of the three measured files it is now below kissat's
Gate: green
Tests: 34 tests of packages/logic that the loop touches passed, 0 failed, run on a copy with the same sources; the whole package not run again; pre-push green on every check, derived and area tests (solver_, prover_) included
Reviewed: 46c7437533060c99805a9eb49c2afc417e2dcfb26af5e593b92f7170cc113942
Pushed: local 89e7c76e094250bda33e4a7790cfc5311fe9de25
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx9Pf4981GzyDtY1XA
