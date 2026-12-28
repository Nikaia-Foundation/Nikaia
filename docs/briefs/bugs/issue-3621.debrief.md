1. **What cost the most:** the build cycle (two `lower-std` runs and a build) and the test runs. After that, the formatter: `nikaia fmt` rewrote the whole of `emit_core_calls.nika`, so I restored HEAD's text and applied my edits again. Finding the cause took only a few turns.
2. **What I looked up:** that `facts.method_callees` maps a receiver's node to the method the call resolves to, user methods included (`Bag::drain`), and that `own_contracts.functions` is the program's own ledger. A pointer to "the emitter renames std methods by name in `emit_core_method_call_body`" would have saved about five greps.
3. **Checks:**
   - Useful: the issue probe on the old binary; a matrix of other method names (it showed `iter`/`keys` already worked, and that `len`/`clone` fail for other causes); the new test; the `--filter drain` tests and 4 more filters; clippy on the crate; pre-push.
   - Wasted: one `sleep 1` background call, and the first `nikaia fmt`, whose whole-file rewrite I threw away.
4. **One change:** say in builder-facts *Core* what to do when `nikaia fmt` rewrites a whole compiler file even though it is said to be in `fmt`'s style. Either the built binary's style drifted from HEAD's, or there is a "format it alone" exception; the brief should say which.
5. **What the issue lacked:**
   - `wrong I7`: the suspected cause was the emitter's `for`, but the rename happens for every `.drain()` call by name, inside a `for` or not.
   - `broke I7`: the issue names `iter` and `keys` as failing, but they never failed; only `drain` did.
   - `knowledge: Core | facts.method_callees[receiver node] holds the resolved ledger key for user methods too, so the emitter can tell a program's own method from std's by checking own_contracts.functions.`
6. **Traps the next builder will meet:**
   - `Fact: Core | target/fast/nikaia fmt reformats all of emit_core_calls.nika (multi-line if bodies re-indented one tab less), so restore HEAD's text and write your edit without a multi-line condition rather than commit a whole-file diff.`
   - `Fact: Core | lower-std rewrites crates/nikaia-compiler/src/nikaia.proofs when a compiler .nika changes, so list it under Files: with the lowered files.`
7. **Work area (emitter):**
   - `Fact: Emitter | The emitter renames std methods by name (drain→into_iter, clone→to_owned/copy_of) in emit_core_method_call_body (emit_core_calls.nika); guard such a rename with emit_call_is_own_method(receiver) (added 2026-12-19, 80893312).`
   - `Fact: Emitter | Still open (2026-12-19, 80893312): a program's own len gets " as i64" through is_length by name, and a program's own clone loses to Rust's derived Clone.`
