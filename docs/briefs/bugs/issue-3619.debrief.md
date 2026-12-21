1. **Most time:** four build cycles, about 15 minutes each. The first went to waste: the call binds type variables from the arguments' types before they are checked (`argument_bindings(contract, found)`), so typing the literal `String` inside `check_arguments` changed nothing. The fourth was lost to `mut given: Ty`: a `mut` parameter is a reference, so the caller's variable must be `mut` too (NK1139). Reading the code first would have saved both.
2. **Looked up:** how a generic call binds (`check_core_call_described`), where literals become owned text (`owned_texts`, `text_literal`, `literal_wants`), and that struct bounds were not recorded at all. A one-line call-flow note in the issue would have saved about 10 turns.
3. **Checks:** the probe matrix on the old binary (useful), `lower` of a scratch file to read the emitted `&"four"` (very useful), the filtered `tests/compiler` runs, pre-push with expectations, the fails-before run on `$NIKAIA_OLD`. Wasted: a 10-minute `tail --pid` wait, and `nikaia check` of one compiler file, which ran over 2 minutes.
4. **Change:** builder.md could say that a `nikaia fmt` which rewrites unrelated lines means the binary's style differs from the file's. Then `git diff` and the pre-push fmt check decide, not a rewrite of the file.
5. **Issue:**
   - `wrong I7`: it suspected `a_bound_the_argument_does_not_meet`. The real cause is the binding taken from the arguments before they are checked, in `check_core_call_described` and `check_core_call_on`.
   - `broke I5`: the `impl Keyed[K: Key]` form came with no probe; it turned out to be a struct-literal path.
   - `knowledge: Core | A text literal becomes a String only through facts.owned_texts, which the emitter writes as String::from.`
6. **Traps:**
   - `Fact: Core | A `mut` parameter in Nikaia is passed by reference, so writing `mut x: T` to reassign it locally makes every caller's variable need `mut` (NK1139); reassign a local copy instead.`
   - `Fact: Core | target/fast/nikaia fmt can rewrite a whole compiler file, continuation bodies one indent shallower, though pre-push's fmt check is green on it; edit by hand and leave it unformatted.`
   - `Fact: Lowering | `nikaia lower F.nika` on a scratch probe shows how an argument is emitted (`&"four"` for a lent type variable) before any build.`
7. **Work area:**
   - `Fact: Checker generics | A call's type variables are bound by argument_bindings(contract, found) in check_core_call.nika and check_core_call_on.nika from the arguments' types before check_arguments retypes them, so a retyped argument must also be rebound there (2026-12-19, 3820146e).`
   - `Fact: Checker generics | A struct's own bounds are recorded in state.declared_bounds under the key "Name {}" by collect_struct, check_collect.nika (2026-12-19, 3820146e).`
