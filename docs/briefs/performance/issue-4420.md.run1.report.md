Result: blocked
Files: none
Commit: none
Body: none
Pushed: none
Tests: none (nothing built; the dependency check ran before any probe or edit)
Gate: green
Deviation: none
Found: item 2 (the lowering's two versions of the fold step and merge plus the length test with L) builds on item 1's "proved below L" in fold_bound.nika, which develop (5a48607da) lacks: `grep -rn 'ADR-367 D4' crates/nikaia-compiler/src` finds nothing; items 1, 3 and 4 are only on queue/prover in commit "A fold counter that fits only below an input length L is proved below L, and check --bounds names L (ADR-367 D4)", not yet integrated onto develop
Needs: #4510 (open; its fix "A fold counter grows by the folded rule's proved range (ADR-367 D3 widening)" sits on queue/prover with this issue's items 1, 3 and 4, and Done when needs both on develop before item 2 can be built)
Changelog: none
Issue: broke I3: the issue does not say that items 1, 3 and 4 and its dependency #4510 are on queue/prover and not yet on develop, so the run started before what item 2 builds on was integrated
Owner: none
Comment: #4420 Item 2 waits for queue/prover to reach develop: items 1, 3 and 4 ("proved below L" in fold_bound, ADR-367 D4) and the #4510 D3 widening are commits on queue/prover only, and develop 5a48607da has neither.
Friction: the issue comment says items 1, 3 and 4 are built, but the tree has none of it; it took 7 calls (grep, fetch, every ref) to find them on queue/prover
Disk freed: none (nothing built)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Needs: #4510, #4536
