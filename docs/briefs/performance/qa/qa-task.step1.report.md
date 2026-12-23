Result: done
Files: crates/nikaia/tests/it/proofs_file.rs
Commit: tests: the proofs-file probe asks a parity, which the walk still hands to the solver
Body: The walk derives next's precondition from its one literal caller and proves n + 1, so the old probe wrote no entry.
Pushed: local 7c07b03197167d0504fe5ec0392a6e9239209b8b
Tests: it proofs_file:: and range_spelling:: 10/10; packages/logic referendum_net_past passes; clippy and pre-push
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Friction: none
Disk freed: none
Reviewed: fab822eac15e214f0595c7fd7db15126b11d15937dc6efcd0fe866a821ab1f65
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
