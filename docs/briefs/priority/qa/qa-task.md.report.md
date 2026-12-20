Result: done
Files: tools/kani.nika
Commit: tools/kani.nika: the len() on text the NK1383 sweep missed is written is_empty(), so the Kani driver builds again
Body: kani_driver_names_a_refusal ran tools/kani.nika, which NK1383 refused (nikaia fix), so no kani.txt was written
Pushed: local 2a362ce712de39184478211637ee6f9fe9227a45
Tests: nikaia test --filter kani in tests/compiler: 12 passed
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Friction: the NK1383 sweep covered tests and crates but not tools/kani.nika
Disk freed: none
Reviewed: a3d4d48039f36d81ff2e42300d31abe23d2a7f134dd3e3320b67563f309e69a3
Attribution:
Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhf7BpkQqdgexnBTF1S
