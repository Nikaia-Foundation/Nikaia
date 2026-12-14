**Status:** nothing is committed. The find→Match slice is built and verified in the working tree, but the report and commit were never written. Still open: 3 `nullable::` Rust tests and `specification::` (EXPECTED.txt needs re-recording), then `pre-push` and the commit.

1. **Most cost:** the bootstrap.
   - The new `find` contract is baked into the binary, so the compiler's own sources had to be lowered twice: once by the old binary (new emitter strings only), then by B1 (migrated sources).
   - The `TextPositions` import had to go into the generated `lowered.rs` headers by hand for that one build.
   - After that, five cycles. Each new defect found by the tests (`?.` field of a copying std type, tier VIEWS, trim/buffer lists, NK1191 on `Match`, `ensures`) cost a cycle.
   - About 36 test programs had to be migrated by hand.
2. **Looked up:**
   - That `std.contracts` is `include_str!`'d (it decides the bootstrap order).
   - That the lowered headers come from `sysroot_package.nika`.
   - That `packages/logic` is lowered into the compiler.
   - That bracket cuts get special treatment in `tiers.nika` VIEWS, `a_trim`, `buffers_a_trim` and `pushed_cuts`.
3. **Checks:**
   - Useful: old-binary probes, the fails-before probes for the three defects, the 65 test programs at `--both-settings` (all green), the scripts' `check` plus 11 script tests, clippy, fmt, the fixpoint, and callgrind.
   - Wasted: one test batch run with a binary copy not named `nikaia` (7 false failures), and one `lower-std` whose hand-added header line was then overwritten.
4. **Change to builder.md:** a section "changing a std signature the compiler itself uses". Give it the order: new Rust names → emitter → old-binary lower → build → migrate → lower → build. Also: hand-patch the generated headers once for a new prelude trait.
5. **What the issue lacked:**
   - `broke I8`: no slice order. The ~440 find sites, and where they are, were left to the run.
   - `knowledge: Core | std.contracts is compiled into the binary, so changing a std signature that compiler .nika uses needs a two-stage lowering`.
   - `knowledge: Lowering | text cuts by bracket are special-cased in tiers VIEWS, check_function a_trim, buffers_a_trim and the pushed_cuts emitter path; a new cut method must join all four`.
   - `rules-gap`: the issue's site count ("38 cuts") leaves out `packages/logic`, the scripts, about 36 test programs and the Rust `it` tests.
6. **Traps for the next builder:**
   - `Fact: Core | a binary copied for test runs must be named exactly nikaia, or script tests silently fall back to target/fast/nikaia and fail`.
   - `Fact: Lowering | lower-std rewrites lowered.rs headers from sysroot_package.nika; a hand-added import survives only until the next lower-std`.
   - `Fact: Lowering | the pushed-cut buffer reuse (ADR-text-reuse-1 D2, #2291) applies only to bracket cuts; before/after cuts pushed into a parameter's list do not take the buffer` (this run's intended Found).
   - `Fact: Measuring | a one-byte text find through str::find(char) costs about 105 instructions a row against about 30 for the memchr crate; search.rs now uses memchr`.
