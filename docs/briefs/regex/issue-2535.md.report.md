Result: done
Files: Cargo.toml Cargo.lock benches/unroll-dfa/Cargo.toml benches/unroll-dfa/src/main.rs benches/unroll-dfa/bench.nika benches/unroll-dfa/README.md
Commit: benches/unroll-dfa: an unrolled if-chain automaton against a table loop and regex-automata
Body: One DFA (`[0-9]{4}-[0-9]{2}-[0-9]{2}`, unanchored, first match per line, 11 states) three ways in Rust: the `if s == k` chain the @unroll lowering would emit, a 256-wide table loop, regex-automata's dense DFA; bench.nika checks equal output at N and 2N lines, counts with callgrind --toggle-collect on each search function per byte scanned, and objdumps the chain for an indirect jump. 2026-12-18, cdc04e62c: chain 16.98 instr/byte (0.84 mispred), table 12.06 (0.01), regex-automata 8.88 (0.01); the chain became a jump table (one `jmp *reg` per byte, branch-free arms).
Fixes: #2535
Pushed: local 3607ec8a07ac62d81dbfa28dabfe900e1bfedcd1
Tests: bench.nika run twice, same figures; the three programs print `matched 829 scanned 2492164` at 20000 lines; pre-push green; clippy -D warnings on the bench crate clean
Gate: green
Deviation: none
Found: The @unroll if-chain automaton is slower than a table loop over the same DFA: benches/unroll-dfa (nikaia run benches/unroll-dfa/bench.nika, 2026-12-18 cdc04e62c) gives chain 16.98 instr/byte and 0.84 callgrind mispredicts/byte, table 12.06 and 0.01, regex-automata dense DFA 8.88 and 0.01; LLVM makes the chain a jump table (one indirect `jmp *%r10` per byte, whose target changes with the state), so lowering `@unroll` over an automaton to an if-chain or `match` costs 41 % over a table; which form the lowering emits for an automaton (table, or code only for states with long literal runs) is no decision yet (ADR-specialization-1 §4, #906).
Needs: none
Changelog: Benchmark: an unrolled automaton (`@unroll`'s if-chain) counted against a table loop and regex-automata's dense DFA, in benches/unroll-dfa: the chain becomes a jump table and costs 1.41× the table's instructions per byte.
Issue: complete
Comment: #906 Item 2 measured in benches/unroll-dfa (#2535): the if-chain DFA becomes a jump table and costs 16.98 instr/byte against 12.06 for a table loop and 8.88 for regex-automata's dense DFA, so @unroll over an automaton should not lower to a chain per state.
Friction: benches/*/bench.nika running a binary by absolute path through `sh -c` is stopped at run time by the option check (NK1308 warning, then the error `an argument of process::run that the program may read as an option`); prefixing `exec ` passes it.
Disk freed: target/unroll-dfa-bench/cargo (the bench build) deleted; target/nikaia-project-tests 447M, / 50G free
Reviewed: f77947c4a334618bd0c83be65aed59607abea0a7647636730840abae01d36a1f
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhh5STUvMhR6eYrPtmJ
