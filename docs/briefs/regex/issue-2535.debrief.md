1. **Most cost:** my first count was wrong. Differencing the N and 2N runs left the input generator, which grows with N, in the figure (45 instructions per byte). Then callgrind dropped the trailing zero fields of its totals line and the parse went out of bounds. A third cost: I ran `wide-ops/bench.nika` just to compare, and it started a release build of the compiler that I had to kill.
2. **Looked up:** `benches/wide-ops` as the model for a callgrind bench script; whether `nikaia-std` already pulls in `regex-automata` with its `dfa` feature (it does, so the lock change is only the new crate); `regex-automata`'s `search.rs`, to explain its figure.
3. **Checks:** the release build, the output comparison, objdump, the bench run twice, pre-push and clippy on the bench crate were all useful. The wide-ops run was wasted. No compiler build, `lower-std` or `nikaia test` was needed.
4. **Brief or builder.md change:** for a measuring order, name the model bench to copy (`benches/wide-ops/bench.nika`) and say "count inside the measured function with `--toggle-collect`; N→2N differencing keeps any setup that grows with N".
5. **What the issue lacked:**
   - rules-gap: it did not fix the DFA or the input (pattern, number of states, byte mix), so the figure depends on my choice. A second pattern with long literal runs would test whether the chain ever wins.
   - knowledge: Measuring | callgrind leaves trailing zero counts off its `totals:` line, so a parser must treat missing fields as 0.
   - knowledge: Measuring | `--toggle-collect=crate::fn` on an `#[inline(never)]` function counts only the search, without input generation or setup.
6. Traps for the next builder:
   - Fact: Scripts | A script's `process::run("sh", ["-c", f"{bin} ..."])` with an absolute path at the start is stopped at run time (NK1308, an argument that may be read as an option); start the command with `exec `.
   - Fact: Scripts | `benches/wide-ops/bench.nika` builds the release compiler when `$NIKAIA` is unset (minutes), so don't run it to check a pattern.
7. For the next builder in this area:
   - Fact: Measuring | `nikaia run benches/unroll-dfa/bench.nika` counts the `@unroll` if-chain DFA, a table loop and `regex-automata` per byte scanned, and checks the chain for an indirect jump with objdump.
   - Fact: Measuring | 2026-12-18 at cdc04e62c: chain 16.98 instructions per byte (0.84 mispredicts), table 12.06, regex-automata dense DFA 8.88; the chain compiles to one jump table.
