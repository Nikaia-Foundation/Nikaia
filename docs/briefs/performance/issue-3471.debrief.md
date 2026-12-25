1. **Most time:** the first benchmark run failed silently. I passed the issue's relative `NIKAIA=target/fast/nikaia`, and `game.nika` changes directory before building, so the build exited 127. The second cost was attributing cost in a stripped binary: I needed a rebuild with line tables and a hand-made parser for per-instruction counts, because `callgrind_annotate` puts everything in `block_on`.
2. **Looked up:** how `game.nika` builds (its manifest, the `runtime.toml` it writes, and the generated `[profile.dev]` with `debug = 0`); whether `Vec[u8]` has `find` (it doesn't; that is #1877); and the Rust entry's run logic.
3. **Checks:** one full `game.nika` run (useful); one line-table rebuild plus callgrind (useful); objdump of the hot loops (decisive). The first run was wasted (relative path), and so was annotating the stale Dec 6 outputs.
4. **Change that would save the most:** a builder-facts line on how to attribute cost in a Nikaia program: the `CARGO_PROFILE_DEV_DEBUG` rebuild and a per-instruction split.
5. **What the issue lacked:**
   - `wrong I7`: its "not traced yet" list (`lines()`, `push`, `match`) describes `main.nika`; after the retarget, `speed.nika` has none of those shapes.
   - `broke I5`: "Done when" asks for a lower ratio, but 62% of the cost waits on the open decision #1877, which the issue calls "not this issue".
   - `knowledge: Measuring | game binaries are stripped and fully inlined into block_on, so callgrind_annotate shows one function; rebuild with line tables to split it.`
6. Traps the next builder will meet:
   - `Fact: Measuring | benches/game/game.nika needs NIKAIA as an absolute path; a relative one fails with exit 127 ("not found") because the build runs after a cd.`
   - `Fact: Measuring | for per-line costs, copy target/game-bench/NAME/{nikaia.toml,runtime.toml,src} and rebuild with CARGO_PROFILE_DEV_DEBUG=line-tables-only CARGO_PROFILE_DEV_STRIP=none RUSTFLAGS='-C overflow-checks=off' nikaia build --cpu=x86-64-v3; the total Ir stays the same.`
7. For the next builder in this area:
   - `Fact: Measuring | reverse-complement speed.nika, x86-64-v3, checks off: 203,533,893 Ir against Rust entry 1's 48,275,724 (4.22x), 2026-12-08, 34bd932a8; main.nika 1,012,395,461 (20.97x).`
   - `Fact: Measuring | in speed.nika the byte scans for '>' and newline cost 127.1M (62%, 5 instructions a byte; Rust's memchr 3.0M); the reversal loops have no checks left, 2026-12-08, 34bd932a8; the next win is #1877.`
