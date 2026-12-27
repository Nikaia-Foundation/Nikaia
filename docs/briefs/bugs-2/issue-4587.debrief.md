1. **Most time:** the failing-client probes, since each waited out the 30 s cleanup deadline, and the 50-run loop (2 min 32 s). One script was refused for a stray `rm`, which cost a turn.
2. **Looked up:** ADR-326 D10 (bind first, then `serve`), Part I 8.2 (`cancel()` on a task handle), ADR-346 D3, and how to set `user-pool` for a single run.
3. **Checks:** the test at both settings, the 50-run loop, the four `http_listen_*` programs, `specification::` and `examples::` (74 s), pre-push, and the late-bind cause check. None was wasted, but `examples::` rewrote the toolchain line in the example lock files, which I had to undo.
4. **Brief change:** list the commits since the issue's failing commit that touch the files it names. That would have shown f2dc3d2e8 (the `dial` retry) at once.
5. **Issue lacked:**
   - `wrong I7`: the cause holds for f878ad139, but `develop` already retried the first connect, so only the hang after a failing client and the `free()` window were left.
   - `knowledge: Tests and the gate | A test that needs a server binds port 0 with net::listen, serves the listener in a detached task and runs its clients in main.`
6. **Traps:**
   - Fact: Core | Building an example or running `it examples::` with a newer local rustc rewrites the `toolchain` line of `examples/*/nikaia.lock`; put that line back before committing.
   - Fact: Tests and the gate | When `main` fails while a detached server still waits in accept, the program ends after 30 s with exit 70 and without main's error; call `server.cancel()` in the `catch` and rethrow.
   - Fact: Tests and the gate | One program runs at one thread with `NIKAIA_RUNTIME_CONFIG=FILE`, where FILE holds `user-pool = 1`.
7. **Work area (new section, Network and http tests):**
   - Fact: Network and http tests | Key files are `examples/http/src/main.nika` (`listen`, `serve`), `crates/nikaia-std/src/net.rs`, `crates/nikaia-std/src/runtime/net.nika`, and the tests `http_listen_*` and `net_tls_round_trip`.
   - Fact: Network and http tests | `net_tls_round_trip` passed 50 of 50 runs at the default user-pool, 25 of them under CPU load, in 2 min 32 s (2026-12-22, the tree committed as 2c594bf5, x86-64 only, not ARM).
   - Fact: Network and http tests | The four `http_listen_*` tests still use `free()`, `dial` and a detached client, so a client failing after its first connect would leave `listen` waiting (read from the code, not run; 2026-12-22, 2c594bf5).
