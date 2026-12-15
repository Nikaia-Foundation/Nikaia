Result: done
Files: tests/compiler/tests/a_wrong_proof_at_off_stops_naming_the_compiler.nika
Commit: The wrong-proof test edits a proved read as the emitter now writes it, &xs[(k) as usize], not index::at
Body: the list-read commit (a list's read is Rust's own &xs[i]) writes a proved index as &xs[(k) as usize]; the test searched the old index::at form, edited no cache entry and the program ran as proved.
Pushed: local fdc40e9b8c25ea5c255b828bca9345879d7a78ea
Tests: tests/compiler a_wrong_proof_at_off_stops_naming_the_compiler passes with --both-settings (failed on HEAD)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Friction: none
Reviewed: 32448be6acd4c83f21dec8d0fb66fd2ebe00a8c8fb8e922ead2bf13c8966c931
Attribution:
Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
