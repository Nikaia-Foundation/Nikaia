Result: blocked
Files: none
Commit: none
Body: To build 1 done, nothing committed. The map-loop harness of #2732 reaches one `catch_unwind`, Rust std's own `std::rt::thread_cleanup`, never a nikaia-std site. Kani main 9bf41c8 debug build, `KANI_REACH_DEBUG=thread_cleanup cargo kani --only-codegen` on the #2732 crate, gives this chain: `HashMap::insert_in` -> block allocator `Where::allocate` -> `nikaia_std::block::Block::first/chunk/next` -> `task_block::segment` -> `SPARE.try_with` (thread_local of `Spares`, which has `impl Drop`, crates/unsafe/task-block/src/lib.rs:449) -> `EagerStorage::get_or_init_slow` -> `destructors::linux_like::register` -> `guard::key::enable::run` -> `std::rt::thread_cleanup` -> `catch_unwind`. So a cfg(kani) arm around the 14 nikaia-std `catch_unwind` sites (To build 2) leaves this path as it is, and Done when cannot hold.
Pushed: none
Tests: plain-Rust probe crates, cargo kani 0.68.0: `thread_local!{static X: RefCell<Vec<u8>> = const {RefCell::new(Vec::new())}}` + harness `X.with(|x| x.borrow_mut().push(1)); assert!(X.with(|x| x.borrow().len())==1)` panics at intrinsics.rs:243; the same with `Cell<u8>` (no destructor) gives VERIFICATION SUCCESSFUL; the #2732 map crate at unwind(3) panics at intrinsics.rs:243. Kani main 9bf41c8, same RefCell<Vec> harness: 8 of 3962 failed (`pthread_key_create` unsupported, `destructors::linux_like::register` missing_definition, `thread_cleanup` catch_unwind, pointer checks)
Gate: green
Deviation: To build 2 and 3 not built, because the decided remedy does not reach the `catch_unwind` the map loop hits
Found: none
Needs: supervisor decision: how a Kani harness gets past a std `thread_local!` whose value has a destructor (task-block's `SPARE: Spares`, reached by every block allocation). Options: under cfg(kani), `SPARE` becomes a destructor-free form or the spare cache is skipped, an unsafe-crate change under ADR-proof-kani-v1; or the D4/D8 decision is restated. Neither Kani 0.68.0 nor Kani main handles a std thread-local destructor, so waiting for a Kani release does not help either. no decision yet
Changelog: none
Issue: wrong I7: the decision assumed the map harness reaches nikaia-std's own `catch_unwind` sites; the reachability graph shows only std's `rt::thread_cleanup`, reached through task-block's `SPARE` thread-local destructor, and a plain `thread_local!` with a destructor fails on Kani 0.68.0 (compile panic) and on Kani main (pthread_key_create, register missing); broke I4: #2732 is named but no Needs/Part of line, as the driver noted
Owner: none
Comment: #2732 The map loop's Kani failure is reached through task-block's `SPARE` thread-local destructor (std `rt::thread_cleanup` -> `catch_unwind`; Kani main also refuses `pthread_key_create`), not through nikaia-std's own `catch_unwind` sites; see #4167's report for the chain.
Friction: Kani main's build dir under /tmp/claude/issue-2732 was gone, so I rebuilt it with `cargo build-dev` (1m37s); the reachability dot dump (`KANI_REACH_DEBUG`) works only in a debug Kani build, not in the 0.68.0 release
Disk freed: 740M of my probe targets; target/nikaia-project-tests 578M, disk 39G free
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhejHSW9Jcz2yNowjhH
Needs: #4210
