Result: done
Files: tests/compiler/tests/par_fold_same_line.nika tests/compiler/tests/par_fold_same_line.stdout
Commit: Test: a par_fold grammar that writes same_line runs over text and Bytes, in pieces and whole, with and without a words: table
Body: Test only, no compiler change. To build 1 was already done by "A @stream walk, a reader and a par_fold entry parse with LineBreaks state, so a grammar that writes same_line runs there" (Fixes #2715, 2026-11-30), whose test covers the @stream walk but no par_fold entry. This adds the missing par_fold test.
Fixes: #1151
Tests: `nikaia test --both-settings --project tests/compiler --filter par_fold_same_line` with the binary of 1b25d5858: 1 passed. Fails-before not done: the fix has been on develop since 2026-11-30, so there was no unfixed compiler to run it against. No cargo build, clippy or lower-std: no Rust and no compiler source changed.
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Friction: none
Disk freed: none (project-tests cache 2.3G, 31G free on /)
Reviewed: a41f84ff98476a5ffc3c970c3fe8796ca6d8d1637c0a244c015d88781536f466
Pushed: local 2dbba093f2143be44a121220b99db17cad237a7c
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx7GuZeyoBgsidSUJk
