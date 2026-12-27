1. **Most turns:** finding how a comptime result gets from the checker to the emitter. I added the every-field `TURN_MARK` turn, then the `facts.member_names` key (`"<span.start>:<S>"`). I also lost two side trips to defects outside the issue: NK1135 on an attribute struct with no fields (`fields_of` returns null), and NK1171 on `Point::fields`, which needed a `[T: Struct]` bound.
2. **Looked up:** where the `Pattern::Members` options are parsed (the Rust grammar block in `parser/mod.rs`). Also how `grammar_values` computes build-time values (`compiled_build_time_value`), and which checks D4 asks for (two fields with one wire name, a field never read). The brief could have named all three, with NK1311/NK1312 reserved.
3. **Checks:**
   - Ran: the probe and the new tests on `$NIKAIA_OLD` (each failed, as it should) and on HEAD with `--both-settings`; the test filters grammar_members, field and turn; clippy and fmt; the `lower-std` fixpoint; pre-push.
   - Wasted: `--bless`, which did not write the missing `.stderr` files, so I wrote them by hand. Also one build cycle spent only on the NK1125 `String?` clone slip.
4. **One change:** builder.md should say that `--bless` does not create a missing `.stderr`, and how to write it by hand.
5. **What the issue lacked:**
   - `broke I3`: no *Locations* for the parser's members options or for the emitter function `emit_grammar.nika` (members reading).
   - `rules-gap`: no rule asks an issue to name the reserved NK codes for the refusals its ADR implies.
   - `knowledge: Lowering | a comptime value the emitter needs goes through check_facts, keyed by span start plus the type name.`
6. **Facts for the next builder:**
   - `Fact: Core | nikaia test --bless does not create a missing .stderr for a new refusal test; write it by hand from the failure output.`
   - `Fact: Lowering | indexing a Vec[String?] and calling .clone() draws NK1125; write v[i]?.clone().`
   - `Fact: Lowering | fields_of returns null (not an empty list) for a struct with no fields; callers must treat null as no fields.`
7. **Topic section:** `Fact: none` (the brief named none, and I measured nothing).
