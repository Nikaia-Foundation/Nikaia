Result: done
Files: crates/nikaia-compiler/src/check_core_leaves.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_leaves.rs
Commit: checker: the help of a refused kept element is written where the refusal is built, no unproved index
Body: Short checks were red on unproved.nika --check (compiler index 971, ledger 970): 11cd7c7b59 patched the last finding by `state.findings[last].help`; the bound's name is now passed into the function that builds the refusal. Messages are unchanged.
Pushed: local 51f5c282cb230cb2555a7affa40fa56edac251f0
Tests: unproved.nika --check current (index 970); tests/compiler --filter element 173 green with --both-settings; clippy clean; pre-push green with expectations (1181)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Friction: none
Disk freed: none; 5.1G cache, 11G free on /
Reviewed: 43b4d1131707957bb218ae0112cd12d07e815e922fa348e35cb022e75d56545d
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtRknhwqsENZBbw9yX
