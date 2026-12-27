1. **Most time:** finding the cause of the 6.8 % ASCII excess. It took a disassembly and four bench variants, one rebuild each, to narrow it to `proven::array`'s pointer cast. The cold build of the scratch bench, with nikaia-std as a dependency, took a few minutes too.
2. **Looked up:**
   - The winnow-grammar-rt source is not in the pinned cargo checkout. I had to clone branch `claude/winnow-grammar-rt-1797374365`.
   - The ported functions are not exposed to user programs. They are reachable from Rust as `nikaia_std::runtime::grammar_{ascii,span}`.
   - The runtime's `test` blocks run under `nikaia test --std`.
3. **Checks:**
   - Useful: callgrind A/B, the bench's agreement mode, Miri, clippy and fmt on proven-index, `nikaia test --std --filter grammar` and `--filter hash --filter table`, pre-push.
   - Wasted: the first `check-unsafe-crates.sh` run, which failed because cargo-miri was missing. Also the hoisted-length bench variant, which counted exactly the same.
4. **One change:** issues that compare against a Rust crate should say how to call both sides. Here: a scratch crate depending on `nikaia-std` and the winnow-grammar-rt branch by path, with `--target-dir target/bench-N`.
5. **What the issue lacked:**
   - `broke I9`: item 2 asks for `.nika` + `.stdout` tests of runtime functions no test program can call. The fitting form is runtime `test` blocks.
   - `rules-gap`: the measurement harness for "Nikaia against the Rust" is not named (which binary, which entry points).
   - `knowledge: Measuring | std runtime functions with no std.contracts entry are measured from a scratch Rust crate calling nikaia_std::runtime::<module>::<fn> against the Rust original.`
6. **Traps:**
   - `Fact: Core | check-unsafe-crates.sh needs cargo-miri on nightly; run rustup component add --toolchain nightly miri rust-src first, or the Miri step fails.`
   - `Fact: Measuring | A Rust-vs-Nikaia instruction gap of a few percent can come from register allocation alone (inlining differences can swing it either way), so read the hot loop's disassembly before rewriting the Nikaia source.`
7. **For the next builder in this area:**
   - `Fact: Measuring | proven_index::array as assert_unchecked + checked slice try_into dropped two moves per word in run_not's loop: ASCII bench 588.05M→531.71M Ir vs Rust 550.55M (2026-12-19, bd414f3b).`
   - `Fact: Measuring | The span bench (line_column + caret at 1,000 offsets of 100 KB) measured 402.74M Ir in Nikaia before bd414f3b and 297.69M after, against Rust 402.56M; the drop comes from CharSearcher inlining in std, not from that commit (2026-12-19).`

Last, the report file changed on disk after my final edit, probably the driver writing to it. I left it alone.
