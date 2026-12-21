Result: done
Files: crates/unsafe/proven-index/src/lib.rs crates/unsafe/proven-index/README.md
Commit: A proved word read is the hinted checked cut, not a pointer cast: winnow-grammar's ASCII scan in Nikaia under its Rust
Fixes: #3933
Body: Items 1 and 2 were built by the earlier run (commit "winnow-grammar's ASCII classes and span places in Nikaia, in std's runtime"). This run measured item 3 with callgrind: a scratch Rust crate that calls nikaia_std::runtime::grammar_{ascii,span} and winnow-grammar-rt's ascii/span (branch claude/winnow-grammar-rt-1797374365), both at opt-level 3. The text is 100,029 bytes with tabs and multibyte scalars, at 1,000 offsets. Span: line_column + caret(width 3) at each offset. ASCII: contains over all 256 bytes for each of the 8 classes, then run + run_not for each class at each offset. A `check` mode asserts the two give the same results and caret texts. The figures before the fix (whole program; 4.88M of it is setup in both): ASCII Nikaia 588,050,546 against Rust 550,550,920 (+6.8 %); span 402,743,274 against 402,563,065 (+0.04 %). The whole ASCII excess is in run_not's word loop: two register moves per word (`mov %rdx,%rbp` / `mov %rbp,%rdx`, 18.78M iterations), caused by `proven::array`'s pointer cast. The fix: `proven::array` now does `assert_unchecked(at <= len && N <= len - at)` and then the checked cut `items[at..at+N].try_into()`, whose checks fold away. After the fix: ASCII Nikaia 531,713,160 against Rust 550,549,272 (-3.4 %); span Nikaia 297,693,240 against Rust 402,561,415 (-26 %). The span gain is not from the fix itself: the rebuilt nikaia-std inlines CharSearcher::next_match into line_column, and the Rust crate keeps it as a call. Other users of proven::array: lowered hash.rs, table.rs, emit_core_calls.rs (the driver's work baseline will show any change).
Pushed: local bd414f3b6429f05353308d6eb5e2e7fefd05f852
Tests: Miri `sh scripts/check-unsafe-crates.sh crates/unsafe/proven-index/` green (15 tests per mode); proven-index clippy -D warnings clean; cargo fmt --all --check clean; `nikaia test --std --filter grammar` 21 passed (the ported ascii/span test blocks), `--filter hash --filter table` 15 passed (the other proven::array users); the bench's `check` mode asserts that Nikaia and Rust agree on line_column, caret, contains, run and run_not at every offset; no fails-before test, since the change is a cost, not a behaviour (the before figures are in Body)
Gate: green
Deviation: item 2's tests are `test` blocks in the two runtime files, run by `nikaia test --std` (the earlier run's choice), not `.nika` + `.stdout` programs: runtime functions without a `std.contracts` entry cannot be reached from a test program
Found: none
Needs: none
Changelog: A proved word read compiles to the checked cut with a hint, not a pointer cast | `proven_index::array` tells the optimiser the run is inside, then cuts it with the ordinary checks, which fold away. The pointer cast kept a word loop's length in two registers. winnow-grammar's ASCII class scan, written in Nikaia, now takes 3.4 % fewer instructions than its Rust (6.8 % more before); its span functions take 26 % fewer, through inlining in std that does not come from this change (#3933)
Issue: broke I9: item 2 asks for `.nika` + `.stdout` tests of runtime functions that no test program can call (they have no `std.contracts` entry); runtime `test` blocks are the form that fits
Friction: cargo-miri was not installed for nightly; `check-unsafe-crates.sh` failed until `rustup component add --toolchain nightly miri rust-src`
Disk freed: 425M (target/bench-3933, the scratch bench); target/nikaia-project-tests 578M, / 46G free of 252G, no new cache entry over 100 MB
Reviewed: 1a87ece4a8a1a041998ea21ff43665cd0a2ca1127b5f45fbd76a049375a8a8b7
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgjRw4muv7VDzhwED8
Supervisor: 2026-12-19: auto-accepted (Result/Deviation as written)
