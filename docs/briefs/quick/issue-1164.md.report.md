Result: done
Files: crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/manifest.rs crates/nikaia-compiler/src/manifest.nika crates/nikaia/src/manifest.rs
Commit: The codegen-units manifest test moves into manifest.nika
Body: Step 3 of the issue: the list of tuples with a `null` part it needed now lowers (9aa8ca997a). The run timed out in its last checks; the supervisor read their result and committed the step.
Fixes: #1164
Tests: `nikaia test --std --filter manifest` 18 passed, the moved test among them; 358 `it` tests (null, tuple, list_, view), clippy, fmt and pre-push (993 expectations) green. Steps 1 and 2 are 60bdf4ec9e and 9aa8ca997a, with their own tests.
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Friction: none
Disk freed: none
Pushed: local c9b0b0b098c0bd5a83517f65de070c4f034088fd
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx7GuZeyoBgsidSUJk
