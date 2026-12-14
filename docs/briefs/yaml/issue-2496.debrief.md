1. **What cost the most:** six lower-std and build cycles, each 5–15 minutes. Three of them came from fixing one layer at a time: the tier walk, then the checker's `expected_either`, then the emitter's wrap. Before that, I spent time on a Rust `wrap_item` change that did nothing, because the walk records no wrap for a tail (`wrap: false`).
2. **What I had to look up:**
   - ADR-282 D13/D14 (the mixed tier and `EitherText`), and that a function tail's either case lives in `check_expect.expect_kept`, not in `expect_type`.
   - That `members[S]` copies field types before the tier pass.
   - That `toml.nika` uses `members`.
   - The keep plan in `buffers.nika` (`made_arguments`), and that an entry's contract types its input as `?`.
3. **Checks:**
   - Useful: probes on `$NIKAIA_OLD`; a temporary `eprintln` of the decided tiers, which showed `Mixed` was already decided; the filtered `tests/compiler` run; the `it` grammar and tether modules; clippy; pre-push.
   - Wasted: the Rust `wrap_item` build; one cycle started while I was still editing; one cycle only to remove a rustc `unused_braces` warning.
4. **One change:** builder.md should say to trace the whole pipeline for a position on one probe (tier, then checker, then emitter, then rustc) before the first build. A debug env var that prints the decided tiers would also save time.
5. **What the issue lacked:**
   - rules-gap: the issue did not say that a rule mixing a view arm with a decoding arm draws NK1104 today. A probe of that shape would have shown the real work.
   - rules-gap: it did not say that an entry called with an input built in the call (`G::e(Bytes(…))`) whose result views it fails in rustc. That was a separate defect.
   - knowledge: Lowering | `members[S]` fields get their types at expansion time (in `grammar_types.nika`), before the tier pass, so a tier has to be marked on `GrammarMember.ty` too.
6. Traps the next builder will meet:
   - Fact: Lowering | A grammar rule's action tail into an either `String` is not wrapped by the tier walk; the checker (`flow.expected_either`) and `emit_grammar` handle it.
   - Fact: Shared checkout | `commit.nika` rewrites `LOWERED_DIGEST` for the committed set, so every step commit that touches `lowered/` must list `lowered.rs` again.
   - Fact: Lowering | `crates/nikaia-std/src/compiler/toml.nika` reads with `members[S]`, so a change to members lowering re-lowers the compiler's own manifest reader.
7. Fact: none
