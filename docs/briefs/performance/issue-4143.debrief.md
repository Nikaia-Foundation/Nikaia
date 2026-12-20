1. **Most time:** waiting on the `--both-settings` test runs, about 25 minutes over two background runs. Next came the design of the reused buffer. I first made one too many decisions in a row (taking the buffer out, then a spare, then a fallback for long lines). Writing the test programs cost about 6 turns of fixing small slips (NK1302, NK1146, NK1106, unused names).
2. **Looked up:** that `Bytes` and `Shared::cut` share one counted owner, the `Held` struct and the code that touches it, the worker's stdin ops, and the manifest's `[build.x86_64-linux]` table for opt-level. The issue gave line numbers, which helped. It did not say that `Bytes` already supports a zero-copy cut.
3. **Checks run:** a callgrind measurement before and after (useful), clippy, fmt, pre-push, and the test filters. The `nikaia-std --lib` unit tests were wasted: the crate has none. The `read` filter (308 tests) was mostly unrelated, and its one flaky failure cost a rerun.
4. **One change:** builder.md could say "nikaia-std has no lib unit tests; its checks are `tests/compiler` programs with `.stdin`". A ready-made template for a callgrind probe project (manifest with `[build]`, io-blocking config) would also have helped.
5. **What the issue lacked:**
   - `broke I5`: the baseline comes from an external repository and generator a builder cannot reach.
   - `rules-gap`: the issue did not warn that copying the unfinished line into a reused buffer is quadratic for long lines.
   - `knowledge: Measuring | a byte_lines program's callgrind figure needs a stand-in input, which awk can generate in the scratchpad`.
6. **Traps:**
   - `Fact: Core | nikaia-std has no #[test] unit tests, so "cargo test -p nikaia-std --lib" proves nothing; std changes are tested by tests/compiler programs.`
   - `Fact: Probes | A Bytes field of a struct takes a view only with .clone() (NK1106), and an index from a loop counter needs a proof (NK1302); a list of structs with for-in avoids both.`
   - `Fact: Probes | A loop catch over io::lines() resumes after NotText, so lines after the bad one are still walked.`
7. **For the next builder here:**
   - `Fact: Measuring | the stdin readers live in crates/nikaia-std/src/io.rs (Held, refill, take_byte_line) and the read op in rt/worker.rs (Op::StdinAt).`
   - `Fact: Measuring | the measure is NIKAIA_RUNTIME_CONFIG=io-blocking.toml valgrind --tool=callgrind BIN < synth.vcf, where BIN is a byte_lines counting program built at opt-level 3.`
   - `Fact: Measuring | on a 102 MB awk-made VCF, the byte_lines count probe was 425,820,712 Ir at 5c7fb99d4 and 104,523,258 at 0be888f39 (2026-12-19); what is left is take_byte_line 26.8M, memchr 23.6M and block_on 25.7M.`
