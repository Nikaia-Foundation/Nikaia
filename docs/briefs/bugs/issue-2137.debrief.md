1. **What cost the most:** proving the test fails before the fix. The child program builds `std` from the checkout, which already held my fix, so the old binary passed. I needed a `git archive HEAD` copy of the whole repo with `NIKAIA_SYSROOT` pointing at it. My first archive held only `crates/`, which failed because the workspace root is needed (`winnow` is inherited from it). That took about 6 turns.
2. **What I looked up:**
   - where `read_here` lives (`rt/mod.rs`, `rt::io`);
   - how `begin_read` chooses between the ring and a worker (`Files::Completion`);
   - that `file-ring` is an unsafe crate whose README must list every `unsafe` site;
   - that a child's `io-method` is pinned through `NIKAIA_RUNTIME_CONFIG` (ADR-303 D5).
3. **Checks:**
   - Useful: gdb (the main thread waits in `open64` under `read_here`); strace of the `auto` run; a Python check of how a FIFO behaves when its flag is cleared; the `rt_` filter on both settings (91 passed); `file-ring`'s tests; the build, fmt, clippy and pre-push.
   - Wasted: the first fails-before run on `$NIKAIA_OLD`, and the archive of `crates/` only.
4. **One change to builder.md:** a line saying a runtime fix is tested before the fix with `NIKAIA_SYSROOT` set to a whole-repo `git archive HEAD` copy, because the old binary still compiles the checkout's `std`.
5. **What the issue lacked:**
   - `wrong I7`: the decision said to clear `O_NONBLOCK` on a FIFO and read it on. Python showed that such a read returns EOF at once while no writer is open. So a FIFO has to go to a worker instead.
   - `broke I5`: it gave no expected output or test shape for the `auto` path through the ring, only the blocking probe.
   - `knowledge: Lowering | io_uring answers a read of an uncached page with EAGAIN when the file was opened O_NONBLOCK, so the flag must be cleared before submitting a regular file.`
6. **Traps:**
   - `Fact: Core | A test program whose child runs \`nikaia run\` compiles std from the working tree, so its fails-before run needs NIKAIA_SYSROOT on a whole-repo \`git archive HEAD\` copy, not $NIKAIA_OLD.`
   - `Fact: Lowering | Any new \`unsafe\` site or libc call in crates/unsafe/* gets a row in that crate's README unsafe table in the same commit.`
7. **Work area:**
   - `Fact: Runtime I/O | rt::io::read_here (idle shortcut, ADR-263 D1) runs before the ring/worker choice in rt::io::begin_read, so a blocking open there stops main in both io-methods (gdb, 2026-11-22, before df56cd18).`
   - `Fact: Runtime I/O | Since df56cd18 (2026-11-22), file_ring::Ring::begin_read returns Ok(None) for a non-regular file and the read goes to an I/O worker.`
