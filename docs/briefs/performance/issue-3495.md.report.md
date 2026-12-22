Result: partial
Files: crates/nikaia-std/src/io.rs crates/nikaia-std/src/abort.rs crates/nikaia-std/src/process.rs crates/nikaia-std/src/rt/mod.rs crates/nikaia-std/src/rt/pool.rs crates/nikaia-std/src/runtime/stdout.nika tests/compiler/tests/stdout_per_thread_buffers_keep_each_call_whole.nika tests/compiler/tests/stdout_per_thread_buffers_keep_each_call_whole.stdout
Commit: std: one stdout buffer per runtime thread, the call as the unit (ADR-output-buffering-v1 D5)
Body: io.rs replaces the one process buffer with a slot per runtime thread (a leaked `&'static Slot` in a const thread-local, kept in a registry that reuses the slots of threads that ended): an 8 KiB buffer, a text of 4 KiB or more goes out uncopied in a writev, and a call larger than the buffer goes out whole under the descriptor's lock (D5.1, D5.2). A print nested in a Display is staged and spliced in before the outer call's text. Emptying points: the own buffer at D3.1-D3.3, at flush and buffering, and at thread end (`Pool::work` calls `out_thread_ended`); every buffer through the registry at child start (process.rs) and program end (D5.5); the panic hook (abort.rs) empties only its own thread's buffer (`out_panicked`, D5.6). D6 failure handling is kept and there is no timer. No Drop guard: a panic poisons the slot's lock, and the next lock recovers it. Rust added for #557/#125: the io.rs runtime only, no new primitive. Ir printing 100000 lines into /dev/null, 2026-12-10, on top of 3ddb194c7: O1 40,568,014 and O3 40,154,523; before 48,712,844 and 48,318,322; the Rust reference 39,117,843 and 36,117,644.
Part: #3495
Tests: new stdout_per_thread_buffers_keep_each_call_whole (--both-settings; covers to-build items 1, 2, 4, 5, 6; passes on the old buffer too, since it guards behaviour the new buffers must keep); --filter stdout_ (5), panic (9), process_ (16), async_stdout (1) all pass; cargo check of nikaia-std clean
Gate: green
Deviation: D5.1 asks for no lock per call; nikaia-std denies unsafe code (lib.rs `#![deny(unsafe_code)]`), so each thread's slot keeps an uncontended std Mutex (try_lock, poison check, unlock on every call): about 96 Ir of fixed cost per println at O3, against Rust's about 50
Found: none
Needs: supervisor decision: a `crates/unsafe/*` crate under ADR-218, with its own ADR, for a lock-free per-thread output slot (a thread-owned buffer that the registry empties at child start and program end only after the owner stops); without it the Done when (fewer Ir than Rust at O1 and O3) does not hold. Left too: item 3 (`io::stdout().whole fn`, stdout.nika plus the NK2104 change; `io::out_whole_begin`/`out_whole_end` exist in io.rs but are not wired to std.contracts yet)
Changelog: Standard output gets one buffer per runtime thread; println into a pipe costs about 17 % fewer instructions, and each call still arrives whole
Issue: complete
Comment: #3495 Per-thread buffers built (D5.1, D5.2, D5.4-D5.7). Ir printing 100000 lines into /dev/null, 2026-12-10, on top of 3ddb194c7: O1 40,568,014 (before 48,712,844; Rust 39,117,843) and O3 40,154,523 (before 48,318,322; Rust 36,117,644). What is left above Rust is the uncontended Mutex per call, which safe code cannot drop (std denies unsafe code); `whole` (item 3) is not built yet.
Friction: `nikaia run` refuses a file under tests/compiler/tests (not the project's entry point), so a test program is first tried on a scratch copy
Reviewed: 6eb936e87e9c245c842fcad09b067e4eed14a203284262b37b16d70058f68034
Pushed: local 0ac3e6aa0d3b0a415b713401d4a0e1a1017e75b6
Disk freed: probe targets in the scratchpad; target/nikaia-project-tests 2.5G, / 5.2G free (87 %), no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Supervisor: 2026-12-13: accepted as partial; item 3 (`whole`) filed as #3766, queued in this lane; the lock-free slot waits on #3554 and on measuring the common path first, so #3495 stays open (blocked).
