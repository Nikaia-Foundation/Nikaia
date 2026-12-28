Result: partial
Files: docs/solver-research.md packages/logic/src/sv_sat.nika packages/logic/nikaia.contracts packages/logic/nikaia.derived packages/logic/nikaia.lock packages/logic/nikaia.proofs
Commit: The SAT core's conflict analysis keeps its lists from one conflict to the next
Body: The lists of an analysis keep their room, the hints of removed literals are ordered by one bit per trail place in place of a sort, shrinking starts at the last literal of a level, and the trail is undone in one pass. The search is unchanged. To 30,000 conflicts the run takes 9.4 %, 6.0 % and 6.5 % fewer instructions on bitvector, hardware-verification and termination-analysis. Section 7.11 has the figures.
Part: #4432
Tests: nikaia test in packages/logic, exit 0
Gate: green
Changelog: none
Reviewed: 725e5278b0118846ea5bd47d994f423654cd1ad4844b76c926d0dc5060d3a1b9
Pushed: local a2f43ab99b26d77447e9bb69cf3deb6cbb27e852
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx9Pf4981GzyDtY1XA
