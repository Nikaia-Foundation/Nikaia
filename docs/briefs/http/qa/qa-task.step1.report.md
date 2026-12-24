Result: done
Files: crates/nikaia/tests/it/function_values.rs
Commit: tests: a method with a mut self receiver is typed fn(mut P, ..) as a value
Body: Since the fix for #4653 the receiver of a ref mut self method is mut, not a view; the test still expected fn(P, keep P).
Pushed: local 03c33819dedb40f626172055f0b81eb9b021b5f0
Tests: the failing it tests and the logic test pass; it lib 35, test --std 275, lowered_digest, clippy, pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none
Reviewed: 9bfc467004ec32456bfef05437b040efd2b47e4bc741517fbd177db9a59be70c
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhePpfb767QBfML149Y
