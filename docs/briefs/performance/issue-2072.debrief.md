1. **Most time:** callgrind of the bench binary hung twice, and each try ran into a 10-minute timeout. The binary waits forever on stdin under valgrind unless `NIKAIA_RUNTIME_CONFIG` points at `io-blocking.toml`. After that came finding a way to store the input's bytes without copying: an owned `Bytes` field drew NK2302, and `ref Bytes` worked.
2. **Looked up:** how a text is read as bytes (Part I §2.6: `s.bytes`, `b[a..<b]`, `Bytes::text`/`text_lossy`); whether a `u8` compares with a char literal (it does); that a struct may hold a `ref Bytes` field; and that the bench builds against `packages/json` by path, so an A/B needs two copies of the bench project.
3. **Checks:** the json package tests, the lower-std fixpoint, fmt, clippy, pre-push, and the A/B callgrind were all useful. Wasted: the two hung callgrind runs, and the `.text()` variant measurement (it gained only 1.5 % and was not kept).
4. **One change:** for a game-bench cost, the brief or builder.md could give the exact A/B recipe: copy `target/game-bench/<name>`, change the dependency path, run `build --cpu=x86-64` with overflow checks off, and run callgrind with `NIKAIA_RUNTIME_CONFIG=target/game-bench/io-blocking.toml`.
5. **What the issue lacked:**
   - `broke I5`: the Found named only the shape serde_json uses as the expected result; it gave no measurable figure or property to compare against.
   - `broke I7`: the cause was unmarked. It held when checked.
   - `knowledge: Measuring | a game-bench binary run under callgrind outside game.nika needs NIKAIA_RUNTIME_CONFIG=target/game-bench/io-blocking.toml, or it waits forever on stdin (#1874).`
6. **Traps:**
   - `Fact: Measuring | callgrind of target/game-bench binaries needs NIKAIA_RUNTIME_CONFIG=target/game-bench/io-blocking.toml, or the run hangs until its timeout.`
   - `Fact: Probes | in a file that writes keep, a struct literal storing text.bytes in an owned Bytes field draws NK2302 for the String parameter; declare the field ref Bytes for a zero-copy view.`
   - `Fact: Probes | String has no start()/positions yet (NK1171), so a cut of a text by byte offset goes through s.bytes[a..<b].text() or text_lossy().`
