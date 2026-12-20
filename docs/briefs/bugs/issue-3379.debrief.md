1. **Most time:** waiting. The interruption made me run the `lower-std`/build cycle a second time on the moved HEAD, and then clippy. Finding the cause took about 10 turns.
2. **Looked up:** I had to search for the emitter's `Ok(value) => value.into()` site (`emit_core_flow.nika`) and from there find `either_catch_parts` in `emit_below.nika`. The issue pointed at `text_tiers.nika` instead.
3. **Checks run:**
   - The issue's probe on the old binary.
   - The neighbouring shapes: a single `String` catch, an owned tuple, an `if` with tuple arms.
   - `nikaia lower` to read the generated Rust.
   - The fails-before run of the new test.
   - Two build cycles, `--filter a_catch_`, pre-push and clippy.

   The `if`-arm probe was wasted: the checker refuses it with NK1245, a separate path that tells nothing about `catch`. Reading `tier_expr` first was also wasted.
4. **Most useful change:** a builder.md line saying that for a rustc "match arms have incompatible types" NK1343, you `nikaia lower` the probe first and grep the emitter for the arm text it wrote, before reading the tiers.
5. **What the issue lacked:**
   - `wrong I7`: the cause is not `tier_expr`/`kinds_joined` in `text_tiers.nika`. It is `either_catch_parts` in `emit_below.nika`, which handles a tuple written out in the code but not a call that returns one.
   - `broke I5`: the probe was written on one line with `}` followed directly by `return`, which does not parse, so it had to be reformatted before it would run.
6. **Facts:**
   - `Fact: Lowering and lower-std | A catch's Ok arm (`value.into()` or a per-part tuple) is chosen in emit_core_flow.nika from `either_catch_parts` (emit_below.nika); a mixed-text mismatch between a guarded value and its handler is fixed there, not in the text tiers.`
   - `Fact: Probes | `if c { pair() } else { ("x", "y") }` with a `(String, String)` arm is refused NK1245 (the arms' types disagree), so it cannot be used as the neighbouring shape of a catch tuple probe.`
7. `Fact: none`
