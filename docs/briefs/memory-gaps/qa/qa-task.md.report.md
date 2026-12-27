Result: done
Files: tests/compiler/tests/a_local_assigned_again_travels_with_the_returned_view.nika crates/nikaia-compiler/src/prove_kept.nika crates/nikaia-compiler/src/bounds_proven.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/bounds_proven.rs crates/nikaia-compiler/src/lowered/prove_kept.rs
Commit: 84c702dd A test's inclusive ranges are marked as meant; fa5b6240 A kept proof's round-trip test lends its text without a copy
Body: The red range_spelling was the lane's test (9c9819021d), marked "// the end included"; NK1350 fixed by dropping a .clone(), with WALK_VERSION 59.1 to 59.2 (walk file changed, walk proves the same); the examples check saw only an ignored leftover examples/http/target, deleted.
Fixes: none
Pushed: local fa5b6240
Tests: range_spelling and no_example_is_neither_run_nor_declared 7/7; a_local_assigned_again both settings ok; pre-push green incl. warnings (504, none above census) and expectations (1279); clippy exit 0; the whole it suite was not re-run
Gate: green
Deviation: the prove_kept.nika test block has no runner filter here, so it was not run on its own (it lowers and builds; the value is not used after the lend)
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: an ignored examples/<moved>/target left in a checkout turns no_example_is_neither_run_nor_declared red (examples/http after d44c055d51); other checkouts that built it will see the same
Disk freed: examples/http 680K; cache 2.3G, 30G free
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDucKZYQzVaLZRap4Fo
