Result: done
Files: docs/specification/adr/adr-prover-method-facts-v1.md
Commit: ADR-prover-method-facts-v1 cites ADR-touch-kinds-v2, which replaced v1
Body: eb3700c0cc added the ADR citing ADR-touch-kinds-v1; the merge with develop archived v1 for v2 (D5 keeps its number). That turned check-adr-refs red, and with it pre_push_staged_only, which runs adr-refs on HEAD's tree.
Changelog: none
Pushed: local adcfcfac670d0fda728ffd7f2869549b01a0ab93
Tests: check-adr-refs green; pre_push_staged_only 1 passed; pre-push green on the staged fix
Gate: green
Deviation: none
Found: none
Needs: none
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none (target/nikaia-project-tests 6.2G, 6.3G free; no new run cache of note)
Reviewed: 72833e463e4d025f5f0d5bcd159afeb20aeb933b3225160b49110e01235b861f
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtRknhwqsENZBbw9yX
