1. The longest stretch was locating the cause. The stack overflow looked like a prover or checker break, because the batch is all prover commits. I tried `check` and `lower` on binaries from `target/bins` and checked the diff for emitter changes. Only the gdb stack-frame sizes showed that the emitter sat at the 8 MB limit. The 10-minute `lower-std` and build cycle was the longest wait.
2. I looked up where `emit_expr_written` lives and how its match is laid out, from `emit_expr.nika`. I also looked up `ulimit -s` and the develop CI state through `gh api`. The brief could have said that a stack overflow in `check_deep_nesting` means the emitter's per-level frame size.
3. Checks that helped:
   - Probes with different chain lengths.
   - A gdb frame-size listing.
   - The `check_deep_nesting` module after the fix.
   - Checks of develop's CI state.

   Wasted: the `target/bins` checks, because none of them was a develop binary. The first two Python edit attempts also failed on wrong line offsets.
4. For the brief or builder.md: say that a red `check_deep_nesting` is frame-size drift, not a logic bug. Give the gdb recipe that prints `$sp` for each frame in the repeating cycle. That would have cut about half the turns.
5. complete (the issue was the QA template plus the log, which had the failing test and its message).
6. Fact: Core | A stack overflow in `check_deep_nesting` is per-level emitter frame growth: `gdb -batch -ex run -ex 'frame N' -ex 'p/x $sp' --args target/fast/nikaia check F` for N over one repeating cycle gives each frame's size, and the fix is to split the big frame (here `emit_expr_written`) out of the recursion path.
   Fact: Core | A `sed -n` listing's line numbers are file lines, so slice a Python list at index n-1. I asserted the arm's closing `},` twice and was off by one both times.
7. Fact: emitter stack | `emit_expr_written` took 2304 B per level and the whole method-chain cycle about 7.8 KB. The limit was 980 to 1000 `.abs()` links before the fix and about 1300 to 1500 after (check on the fast build, 2026-12-21, commit a3d4c5c4). The test takes 1000. Re-measure after emitter changes; the doc comment in `check_deep_nesting.rs` still says 1,600.
