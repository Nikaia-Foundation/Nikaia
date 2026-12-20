1. **Most time:** the background build cycle (lower-std, build, lower-std), about 10 minutes. Second came finding how a std enum is declared: the runtime `.nika` file, the `lib.rs` re-export, `std.contracts` and the prelude, in four places I found one at a time.
2. **Looked up:** the ADR-330 D8 text; the `runtime/target.nika` → `target.rs` → `std.contracts` pattern for a std enum written in Nikaia; and the prelude `pub use crate::X`, without which the lowered program cannot name `meta::Access::Owned`. I also looked up how `T::name` and `T::doc` flow from the checker fact to the emitter (`reflected_names` in `check_core_pilot.nika`, `emit_expr.nika`, `emit_core_places.nika`).
3. **Checks run:** the probe, the new test on the old and new binaries, the cycle and one fixpoint build, clippy, fmt, the `contracts::` tests and pre-push. None was wasted. The fixpoint build was a no-op (0.09 s), but it was the confirmation the rules ask for.
4. **One change:** a builder-facts line for "add a std type written in Nikaia" listing all four places. It would have saved about six lookup turns.
5. **What the issue lacked:**
   - `knowledge: Lowering and lower-std | a std enum written in Nikaia lives in src/runtime/X.nika, is re-exported by a pub mod in lib.rs, needs a [type."mod::T"] entry with variants in std.contracts, and a prelude pub use crate::mod so programs can name mod::T::Case.`
   - `rules-gap: the issue named the suspected checker and emitter places, but not the pair that already works and only needs mirroring (reflected_names/reflected_docs in check_core_pilot.nika, emit_expr.nika, emit_core_places.nika).`
6. **Traps the next builder will meet:**
   - `Fact: Probes | a std enum (par::Order, meta::Access) in an f-string hole reaches rustc as NK1343 (no Display) instead of NK1201; print it with {a:?}.`
   - `Fact: Probes | a type with arguments before :: (Shared[i64]::access) is a parse error; ask it through a type parameter instead.`
