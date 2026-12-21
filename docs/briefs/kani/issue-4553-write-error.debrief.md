1. **Most time:** the two Kani runs, about 19 minutes together: 567 s through `nikaia test --kani` and 568 s again through `cargo kani --verbose`. I needed the second because the first output hides CBMC's symex log.
2. **Looked up:** run 1's report and #4558's report, which already held amendment 9 measured on a scratch copy and the remaining costs. I also had to check that amendment 11 (HEAD) existed only as ADR text, with nothing built. The brief could have said "amendment 9 was measured in run 1; #4558's report holds the next costs".
3. **Checks:** `cargo check`, clippy, fmt, 47 output tests, pre-push (expectations step) and two Kani runs. None was wasted. The first Kani run could have been the verbose one from the start, saving 9.5 minutes.
4. **Change that would save the most:** builder.md, or the Kani facts, should say to run `cargo kani ... --verbose` by hand on the generated kani-crate from the start. The `nikaia test --kani` run hides the symex log, which is what names the next cost.
5. **What the issue lacked:**
   - `wrong I7`: the cause ("io::Error's drop alone costs the verdict") is not the whole cost. Run 1 and #4558 had shown other costs before this run began.
   - `broke I4`: *Done when* depends on amendment 11's arms (#4561), which are not built, and the issue does not name that dependency.
   - `knowledge: Core | a Kani probe's place under ~/.cache/nikaia/test-places can be pruned mid-run, so a manual cargo kani there ends with a getcwd error`.
6. **Traps:**
   - Fact: Core | `nikaia test --kani` prints only `CBMC failed with status 6` on out-of-memory; rerun `cargo kani -Z function-contracts -Z loop-contracts -Z stubbing -Z unstable-options --verbose --cbmc-args --max-field-sensitivity-array-size 1024` in the test place's `target/nikaia/build/kani-crate` to see what CBMC unwinds.
   - Fact: Core | an ADR amendment commit does not mean its arms are built; grep for the `cfg(kani)` arm in the named file before counting on it.
7. **For the next builder in this area (Kani mode):**
   - Fact: Kani mode | key files: `crates/nikaia-std/src/io.rs` (`WriteError`, `Fd::write` kani arm), `error.rs:36` (`NIKAIA_TRACE` env read), `rt/config.rs:75` (config path env read).
   - Fact: Kani mode | the #4553 probe (`shown.nika`, stdout `5`) under `ulimit -v 7812500` runs out of memory after 567 s at 6f28283a (2026-12-21), mostly in core `memchr_naive` (888), `memchr_aligned` and `memcmp` (272 each); no `io::Error` or `Backtrace` is left in the symex log.
