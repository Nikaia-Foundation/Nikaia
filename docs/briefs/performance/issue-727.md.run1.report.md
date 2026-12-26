Result: blocked
Files: none
Commit: none
Pushed: none
Tests: none (nothing built; checked that benches/lowering exists with the 3 097 302 032 Ir figure, and that no commit in the last 400 names #727)
Gate: green
Deviation: none
Found: Lowering a package does the same work three to five times (#727): the owner's comment of 2026-10-20 says the four ways left to the goal (1 640 M Ir, today 3 097 M by benches/lowering/lower.sh count) are not local and each needs a decision. No ADR in docs/specification/adr/ decides any of them (grep for mimalloc, lg_verify, RodeoReader finds nothing): (1) merge the ledger walk and the check walk (an architecture change), (2) a faster allocator, mimalloc (a new dependency), (3) a lock-free interner read and a faster parser inside the winnow-grammar git dependency, (4) skip lg_verify's re-check of certificates the search just made (a trust decision); no decision yet
Needs: supervisor decision on the four ways left for #727 (merge the ledger and check walks; mimalloc; changes inside winnow-grammar; skipping lg_verify), each recorded in an ADR, before a builder runs #727 again
Changelog: none
Issue: broke I6: #727 is labelled ready, but its last comment says that everything left needs a decision, so it should carry `decision` until those are made
Owner: none
Comment: #727 Builder run 2026-11-20 stopped before building: the four ways left (merge the ledger and check walks, mimalloc, the interner and parser in winnow-grammar, skipping lg_verify) each need a decision and no ADR records one. The issue should be labelled `decision` until they are made.
Friction: none
Disk freed: none (nothing built; target/nikaia-project-tests not touched)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Needs: #2430
