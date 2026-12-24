Result: done
Files: Cargo.lock crates/nikaia-std/Cargo.toml crates/nikaia-std/src/rt/mod.rs crates/unsafe/file-ring/src/lib.rs crates/unsafe/file-ring/README.md tests/compiler/tests/rt_a_fifo_read_in_a_task_lets_main_go_on.nika tests/compiler/tests/rt_a_fifo_read_in_a_task_lets_main_go_on.stdout
Commit: A FIFO read in a task opens O_NONBLOCK and goes to an I/O worker, so main goes on
Body: Reproduced on develop 1b6216b63 (gdb: the main thread in open64("fifo") under rt::io::read_here, with io-method blocking and auto alike; auto never reached the ring because read_here runs first). Probe: child `use std::fs` / `fn main() throws { async fn { let bytes = fs::read("fifo", fs::Root::Anywhere) catch { return }; println(f"read {bytes.len()}") }; println("main ends"); fs::write("fifo", fs::Root::Anywhere, "hello") }` with `mkfifo fifo`: before `; exit 124` (timeout 60) on both paths, after `main ends, read 5; exit 0` on both (read_here's doc: None for a pipe, the runtime reads it). Fix, per the supervisor's decision of 2026-11-18: read_here opens with O_NONBLOCK (custom_flags, no extra syscall on ADR-263 D1's path; nikaia-std gains `libc` under cfg(unix) for the constant only, already in every build) and drops a non-regular file's descriptor, the worker opens the path again. Ring::begin_read (file-ring) opens O_NONBLOCK too and now answers Ok(None) for a non-regular file, which rt::io::begin_read sends to a worker; a regular file has the flag cleared with one fcntl(F_SETFL, 0) before the ring (io_uring answers EAGAIN on an O_NONBLOCK file's uncached page), listed in file-ring's README unsafe table. read_many keeps its plain blocking open (its caller waits anyway). strace of the auto run: openat(fifo, O_RDONLY|O_NONBLOCK) by read_here and by the ring, then the worker's blocking openat, main's write, io_uring_enter.
Fixes: #2137
Tests: new tests/compiler/tests/rt_a_fifo_read_in_a_task_lets_main_go_on (both io-methods) FAILED on the unfixed std (NIKAIA_SYSROOT on a git archive of HEAD: `blocking: ; exit 124`, `auto: ; exit 124`), green after; `nikaia test --both-settings --filter rt_` 91 passed; file-ring `cargo test` 7 passed; cargo build fast, cargo fmt --all, clippy -D warnings (workspace and file-ring) clean; pre-push green (page-examples skipped)
Gate: green
Deviation: the supervisor's decision clears O_NONBLOCK with fcntl on a non-regular file's descriptor before reading it; built otherwise: the ring hands a non-regular file to a worker, which opens it blocking, since a FIFO read after clearing the flag ends at once, empty, while no writer has come (checked: python os.open(fifo, O_RDONLY|O_NONBLOCK), F_SETFL without it, os.read gives b''), so the flag is cleared (fcntl) only on a regular file going to the ring
Found: none
Needs: none
Changelog: A task reading a FIFO no longer stops the program: the idle shortcut and the io_uring path open the file without waiting for a writer and hand a non-regular file to an I/O worker (#2137).
Issue: complete
Friction: none
Disk freed: scratch HEAD copy removed; target/nikaia-project-tests 560M, / 14G free of 252G, no new cache entry over 100 MB
Reviewed: fdfee6c9bb11b83bd377573dba4fce81b803bc2666a7a4813beebdccd289b01b
Pushed: local df56cd18baaa81374e5c1c700ecb46290f027c60
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-11-22: auto-accepted (Result/Deviation as written)
