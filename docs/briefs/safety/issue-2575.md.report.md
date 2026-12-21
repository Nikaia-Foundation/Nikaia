Result: done
Files: scripts/miri-pointers.nika .github/workflows/stage.yml crates/unsafe/privileged-start/src/lib.rs
Commit: The test programs with a pointer operation run under Miri, Stacked and Tree Borrows, in Stage (ADR-pointers-v1 D11)
Body: Items 1-10 were built by earlier runs (5b5c551a2, 9680be1fb, e7694d0ec, 2a9f05e4e for item 8's ledger, 557579d93 for item 10 under #3851, 09845a42c/78173f536); I checked each item's tests are in tests/compiler/tests. This run built item 11 in three commits. (1) "Raw pointers: raw::address of a list element carries the whole run's provenance": the Miri run showed Part III 15.1's own example is UB under Stacked Borrows, since raw::address_mut(buf[0]) lowered to a &mut of one element. It is now std's raw::element_address[_mut](&xs, i) (checker fact CheckFacts.sequence_indices, emitter in emit_core_calls.nika). (2) "task-block: a freed block's page header and free-list link are reached by the chunk's exposed provenance": in both models every program that freed a small block was UB in the class allocator's give(). (3) The Miri job: scripts/miri-pointers.nika and stage.yml job pointer_programs_miri, which promote waits for; privileged-start answers false under cfg(miri).
Fixes: #2575
Pushed: local 42316d28c (and c58ac28f2, d87e0aff6)
Tests: nikaia run scripts/miri-pointers.nika: 34 programs, 68 runs, 0 failed, 1 stopped at fdopen (Miri has no shim). Before the fixes: 12 failed (3 by the element lowering under SB, 7 in task-block give, 2 by isolation). nikaia test --filter raw_ --filter pointer --filter unsafe: 91 passed. --filter task_ --filter async_ --filter block: 359 passed. sh scripts/check-unsafe-crates.sh for privileged-start and task-block: green (tests, clippy, Miri SB and TB). pre-push: green for each commit. cargo clippy -D warnings: red on develop, not mine: crates/nikaia-compiler/src/lowered/view_changes.rs:357 `vc_names_in_stmt` is never used (from the #4282 commit 09845a42c).
Gate: green
Deviation: none
Found: Clippy is red on develop: `cargo clippy --all-targets -- -D warnings` gives "crates/nikaia-compiler/src/lowered/view_changes.rs:357:15: error: function `vc_names_in_stmt` is never used". Traced to the #4282 commit 09845a42c ("a pointer used after the move into the keep..."), which moved the name walk onto stmt_names_name and left the old function in view_changes.nika. It should pass with no error (CLAUDE.md, cheap checks).
Needs: none
Changelog: CI: the test programs with a pointer operation run as lowered Rust under Miri, with Stacked Borrows and Tree Borrows, before `main` moves (`nikaia run scripts/miri-pointers.nika`, ADR-pointers-v1 D11); `raw::address(xs[i])` of a list element gives a pointer `offset` may move along the run
Issue: broke I9: Done when asks for the Miri job to be green on develop, but such a job lives in Stage (stage.yml, before main), and only a CI run on GitHub can show it green
Comment: #2575 Item 11 is built: stage.yml job pointer_programs_miri runs scripts/miri-pointers.nika (34 pointer programs, Stacked and Tree Borrows, 0 failed locally on nightly 2026-12-20). Its first green Stage run is still to be seen on Actions.
Friction: none
Disk freed: target/miri 659M, crates/unsafe/task-block/target 529M, crates/unsafe/privileged-start/target 11M; target/nikaia-project-tests 5.1G, / 34G free; new cache entries over 100 MB: rlib/4f5e82b2 446M, rust-library-splice 882M+884M, rust-library-user 922M+924M
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
