Result: done
Files: crates/nikaia-std/src/compiler/check_core_method.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_core_method.rs tests/compiler/tests/trait_method_named_push.nika tests/compiler/tests/trait_method_named_push.stdout tests/compiler/tests/trait_method_named_push.stderr
Commit: checker: a receiver of a known type asks its own method whether the call changes it, not every method of that name
Body: check_core_method_changes (ADR-278 D18's mutates column) asked every own and library method named like the call; a user trait's `push` (not mutating there) broke the agreement, so `vs[0].push(3)` was no changed element and lowered through proven::read. Now a Named receiver whose `Type::method` resolve_method finds asks only that contract; an unresolved one keeps the candidates. The test also covers `clear`.
Fixes: #1298
Tests: trait_method_named_push --both-settings ok, and it failed on the unfixed compiler (NK1343 rustc `cannot borrow data in a & reference as mutable`, for push and clear); 10 tests/compiler programs with `v[i].push/clear/sort/...` or the mut-change refusals ok; lower-std fixpoint clean; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A method called on a value of a known type no longer looks at like-named methods of other types to decide whether the call changes its receiver (a trait method `push` broke `v[i].push(x)`).
Issue: complete
Friction: none
Disk freed: none (target/nikaia-project-tests absent; / 23G free of 252G; no new cache entry over 100 MB)
Reviewed: eab4d743f01b410d71ad2ad072d1c7aef3b19844ad2589e47e333e2b44a39bd1
Pushed: local bbe2043d08c6fb99aa8515a43bc93aaf847ff6f1
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
