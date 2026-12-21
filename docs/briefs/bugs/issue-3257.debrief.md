1. **What cost the most:** two wasted 10-minute cycles. I started the full lower-build-lower cycle before running `$NIKAIA_OLD lower-std` alone. One cycle stopped on a name clash (`declared_field_type` already exists in `sharing.nika`, NK1148). The other stopped on `shape.clone()` of a `String?` (NK1125). The old binary's `lower-std` alone would have shown each in seconds.
2. **Looked up:** the fields of `BufferAsk`, how `Local` is built, that `walk.target` holds the impl's type, and that `ask.own.types[...]` has field `Ty`s. The commit for #2961 (`git show 14f60e695`) gave me most of this quickly.
3. **Checks:**
   - Useful: the issue's probes on HEAD (still failing), the old-binary run of the new test (fails before), the fixpoint `cmp`, `--both-settings` on the new test, the `join` and `buffer` filters, clippy on `nikaia-std --features compiler`, and pre-push.
   - Wasted: the first two full cycles.
4. **One change:** builder.md should say plainly to run `$NIKAIA_OLD lower-std` alone after every edit of a `.nika` until it is clean, and only then start the cycle. Core has this as a facts line, but the cycle recipe in builder.md comes first and invites starting it right away.
5. **The issue:**
   - `wrong I7`: it calls its proposed fix (checker facts into BufferAsk) traced. The cause was right, but `BufferAsk` is also built where no checker facts exist (`tether.rs`, `keep.rs` in the contracts step). That fix would need Rust in several places and would not cover those paths.
   - `knowledge: Lowering and lower-std | buffers.nika receiver_written_type narrows a method by the receiver's type as the source shows it (written type, list literal, a struct's declared field), and the buffer pass has no checker facts.`
6. Facts for the next builder:
   - `Fact: Lowering and lower-std | A new helper fn in a compiler .nika shares one namespace with the whole package (NK1148 on a clash), so grep crates/nikaia-std/src/compiler/*.nika for its name before the first cycle.`
   - `Fact: Lowering and lower-std | BufferAsk is built from the parse alone on every path (keep.rs, tether.rs, check/host.rs), so a buffer rule can't rely on checker facts; read the receiver's type from the AST and ask.own.types.`
7. `Fact: none` (no topic section).
