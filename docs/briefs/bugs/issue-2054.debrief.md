1. **Most time:** the build cycle (`lower-std` twice plus the build) and the 30 trait test programs at both settings. Finding the cause took few turns. I spent one turn reading the cycle output before it had finished, which was a wasted poll.
2. **Looked up:** where the trait method head is written (`emit_item.nika`, near "`+ Send` follows the executor") and how code parameters get spelled (`emit_fn_code_that_changes` and `_crosses` in `emit_function.nika`). I also checked that the toolchain is stable only, so naming `CallRefFuture` is not an option. The issue named the file, but not the line or this constraint.
3. **Checks:** I ran the probe on `$NIKAIA_OLD` and on the new binary, a plain-Rust `rustc` experiment, the cycle, the new test on both binaries, `--filter trait` (30 programs) and pre-push. None was wasted. The plain-Rust experiment settled the fix before any build.
4. **Change that would save the most:** builder.md could say that a `rustc` file of a few lines is the cheapest way to test a candidate lowering before the 10-minute cycle.
5. **What the issue lacked:**
   - `knowledge: Lowering and lower-std | stable Rust cannot bound the future of an `impl AsyncFn` parameter (`CallRefFuture`), so a `+ Send` promise on a method that awaits such code can never be kept`
   - Otherwise complete: the probe, the suspected file and the settling check were all there and correct.
6. **Traps:**
   - `Fact: Lowering and lower-std | A trait method head promises `-> impl Future + Send` at user-parallelism yes (emit_item.nika), and since #2054 it leaves `+ Send` out when a code parameter lowers to `impl AsyncFn..`; a call on a known type still gets the impl's own Send from Rust.`
   - `Fact: Probes | A lambda's unused `let w` prints an NK warning on stderr; name it `_w` in a test program that has only a `.stdout`.`
7. `Fact: none`
