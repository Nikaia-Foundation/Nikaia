1. **Most turns:** cutting the "after the async-closure panic" path down to its smallest harness (h0 to h7 under `cargo kani`, each a few minutes). Next was the second build cycle: the ADR's `async move` spelling broke tasks that borrow a local. Last was undoing `nikaia fmt`'s drift of about 2000 lines in emit_core_calls and emit_core_flow.
2. **Looked up:** every `async ||` emit site, spread over five files (a grep the brief could have listed); #4414's hand harness and the `cargo kani` flags, both buried in #4414's run report; and that Nikaia has no `?` (a throwing call propagates by itself).
3. **Checks:**
   - Useful: the fails-before run on `$NIKAIA_OLD`, `kani_mode_*` on both settings, the plain-lower byte comparison, the scratch `nikaia test --kani` with a borrowing task, and `cargo kani` with the harness.
   - Wasted: the first full cycle with `async move`, and two scratch runs lost to my own probe slips (missing `throws`, then a `?`).
4. **One change:** a builder.md line: "never run `nikaia fmt` on a whole shared `.nika`; check that only your hunks change (`git diff --stat`) before you continue."
5. **What the issue lacked:**
   - `broke I7`: the *Done when* assumed the async-closure panic was the only thing between the crate and a verdict, and nobody had run past it.
   - `wrong I7`: the decided `|| async move` was never tried on a task that borrows a local, and rustc refuses it there.
   - `rules-gap`: no rule asks a Kani issue to list every construct kani-compiler refuses in the crate, for example the stream chain's `async move ||` (an AsyncFnMut).
6. **Traps:**
   - `Fact: Core | nikaia fmt on emit_core_calls.nika or emit_core_flow.nika rewrites about 2000 lines of others' code (continuation indents); rebuild the file from HEAD plus your own edits.`
   - `Fact: Lowering | In Kani mode a closure that returns an async block must not be move: write || async { B }, because move takes the locals a task borrows (NK1343 use of moved value).`
   - `Fact: Syntax gaps | Nikaia has no ? operator: a call to a throws function propagates by itself, and in_task(3)? is a parse error.`
7. **For the next Kani builder:**
   - `Fact: Kani | The hand run is ulimit -v 7812500; cargo kani --output-format terse -Z function-contracts -Z loop-contracts -Z stubbing -Z unstable-options --harness NAME --cbmc-args --max-field-sensitivity-array-size 1024 in the kani-crate under ~/.cache/nikaia/test-places/<hash>/<n>-NAME/project/target/nikaia/build (2026-12-20, c1522edd).`
   - `Fact: Kani | After c1522edd (2026-12-20) the async probe's crate stops at kani-compiler intrinsics.rs:243 (catch_unwind); the smallest harness that panics is nikaia_std::task::admitted(Adaptive::new()), while Adaptive::new() alone verifies.`
   - `Fact: Kani | The scratch kani crate's target/ grows to about 700 MB per probe (2026-12-20); delete it after use.`
