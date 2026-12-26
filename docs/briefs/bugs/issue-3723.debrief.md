1. **Most cost:** the `with` struct update. First rustc said the hidden field was missing. Then, once I filled it with `PhantomData`, rustc said "type annotations needed for Id<_>". The fix was to keep `..base` whenever the struct has hidden fields. Each attempt cost a full lower-std/build cycle. One more cycle at the end was spent on two NK1261 warnings (`ref String` parameters) that only pre-push's warnings census caught.
2. **Looked up:** every place the emitter builds a struct value or pattern: `emit_core_struct_lit`, `emit_place_all_defaults`, `emit_core_with`, `attribute_in_rust` in emit_misc, and the two Named-pattern sites in emit_core_match. I also had to find where `EmitState` tables are built (`emit_contracts_state`), and confirm that Nikaia has no generic enums, which makes the enum half of the decision moot.
3. **Checks run:** the issue probe on the old and new binary; the known test, failing first and then moved by `--known`; `--both-settings` filters `a_type_parameter`, `generic`, `pattern` and `with_`; nikaia fmt; cargo fmt; clippy; pre-push. None was wasted. The `with_` filter took long but found the case that was red on develop already.
4. **One change:** have builder.md say to run the warnings census on the changed `.nika` before the cycle, not only at pre-push, since NK1261 (`ref String`) shows up late.
5. **What the issue lacked:**
   - `knowledge: Lowering | every emitter site that writes a struct literal, a struct update or a struct pattern has to know about a field the emitter adds`. It is not a rule an issue is asked to hold.
   - `rules-gap`: the decision covered enums, which Nikaia cannot declare generic.
   - Otherwise `complete`.
6. **Traps for the next builder:**
   - `Fact: Lowering | map.get(k) ?? [] on a map of Vec is refused by lower-std with NK1185 (a view vs an owned fallback); match on null with a binding arm instead.`
   - `Fact: Core | a new String parameter written ref String passes the build but turns pre-push's warnings census red (NK1261); write plain String.`
   - `Fact: Lowering | a struct with a hidden PhantomData field cannot drop its base in a with that names every field: rustc cannot infer the parameter, so keep ..base.`
7. **Work area:** `Fact: none` (no topic section was named, and I measured nothing).
