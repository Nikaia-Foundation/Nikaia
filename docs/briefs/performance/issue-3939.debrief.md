1. **Most cost:** my first try only changed the receiver's signature, and it cost two full bootstrap cycles. The build then broke in 14 compiler sites with `*self` errors, and the broken lowered files had to be regenerated with `$NIKAIA_OLD`. After that came one more cycle for the `non_snake_case` lint on the `__lent` twin, which clippy caught only after the build.
2. **Looked up:** where `&self` is emitted (`emit_function.nika` params, `emit_item_receiver`) and where `derive(Copy)` comes from (`facts.copies`). Also the "here twin" forwarding precedent, the shape of `EmitScope`, the shape of a lowering test (one that calls `nikaia lower` and greps the output), and the `[build.x86_64-linux]` table for an optimized probe.
3. **Checks run:** the probe matrix (old and new binary), the new test in both settings and its fails-before, 7 `it` groups, clippy, the `lower-std` fixpoint, pre-push with expectations, and callgrind twice.
   - **Wasted:** the first full cycle (wrong design), and the callgrind of the issue's own probe, which can't show the load.
4. **Change to builder.md:** a lowering change that alters a signature should first be probed with `nikaia lower` on a body that uses `self` as a value (`return self`, `self == X`, passing `self` on), on the draft binary, before any `lower-std`.
5. **What the issue lacked:**
   - `broke I5`: the probe is a property that doesn't show in a binary; LLVM argument promotion already removes the load (549,026 Ir both ways, 2026-12-16, 5664e8145).
   - `broke I7`: it named no cause site (`emit_function.nika` params) and no constraint (the body and the checker's facts treat `self` as lent).
   - `rules-gap`: its Done-when needs `grammar_ascii`, which only the open #3933 brings, but the issue didn't name #3933 as a dependency.
6. **Traps for the next builder:**
   - Fact: Lowering and lower-std | The emitter and the checker's facts write `*self` and the like for a lent `self`, so changing a receiver's Rust form needs a forwarding twin (as `here_twin` and `__lent` do), not a signature edit.
   - Fact: Lowering and lower-std | A generated helper name with `__` (`m__lent`) needs `#[allow(non_snake_case)]`, or clippy `-D warnings` fails on the compiler's lowered files.
   - Fact: Lowering and lower-std | When the new binary has written broken lowered files, `$NIKAIA_OLD lower-std` regenerates them from your `.nika` without a reset.
7. **For the next builder in this area:**
   - Fact: Measuring | A `&self` vs `self` A/B needs a method that LLVM can't promote (a loop body over a slice); a trivial `@inline(never)` getter counts the same both ways (549,026 Ir, 2026-12-16, 5664e8145).
   - Fact: Measuring | A 16-byte `Class{lo,hi}` scan `run(self, text, from)` over 16,000 bytes: `run` 304,000 → 280,000 Ir, whole program 1,211,166 → 1,187,166 Ir (2026-12-16, commit 7d9b6237 vs 5664e8145, opt-level 3, codegen-units 1).
