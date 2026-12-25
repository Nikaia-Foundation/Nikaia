1. **Most time:** the Nikaia programs that read standard input hung under callgrind. Two runs sat for about 10 minutes, and hung processes stayed behind after `timeout`, because valgrind ignores SIGTERM. One `--trace-syscalls` run found the cause: valgrind 3.22 runs `io_uring_enter` with a wait as a call that does not block, so the stdin worker never runs.
2. **Looked up:** the fastest Rust entry and its crates (from the game's website), which hasher an untrusted map gets (`hash.rs`, ADR-010 D5), the `--trust` output, and the runtime's `io-method` setting (`rt/config.rs`). The brief could have named the keyed hash (SipHash) and said that the README from the parent issue (#1611) does not exist yet.
3. **Checks run:** `nikaia check`, `fmt --check`, pre-push with my files staged, the harness run in full for k-nucleotide, and output compared with Rust's at two input sizes. Wasted: the two hung valgrind runs, and the first callgrind loop, which never finished.
4. **One change to builder.md, game section:** "a program that reads standard input needs `NIKAIA_RUNTIME_CONFIG` with `io-method = "blocking"` under valgrind 3.22", plus "use `timeout -s KILL` around valgrind".
5. **What the issue lacked:**
   - `broke I4`: no input size or unit for the rows.
   - `wrong I3`: item 4 points at `benches/game/README.md`, which does not exist yet.
   - `rules-gap`: the issue does not say that the input marked untrusted means SipHash against Rust's foldhash. That is the main known cost, and it is by design.
6. **Facts for the next builder:**

Fact: Core | A Nikaia program that reads standard input (or awaits other I/O) hangs for ever under valgrind 3.22 because valgrind runs `io_uring_enter` with a wait as non-blocking under its thread lock; run it with `NIKAIA_RUNTIME_CONFIG` pointing to a file with `io-method = "blocking"`, and wrap valgrind in `timeout -s KILL`, since it ignores SIGTERM.
Fact: Core | Map keys from untrusted input get std's `RandomState` (SipHash-1-3, `hash.rs` `Keyed`), and `trusted: true` gives Fx; when a benchmark loses, measure a trusted control in scratch to separate the hash's cost from the code's.
Fact: Core | `sort_by_key` with a lambda that returns a `String` part of its item, and `==` between a cut of a `Vec[u8]` and `Bytes`, both pass the checker and fail in rustc with NK1343; `Ordering` has no `then`.
