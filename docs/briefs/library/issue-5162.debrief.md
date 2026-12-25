1. **Cost:** four build cycles of about 5 to 10 minutes each. The third came from a red test (NK1233 beside NK1110), the fourth from removing `fmt`'s unrelated hunks from `emit_core_calls.nika`.
2. **Looked up:** ADR-type-kinds-v1 D9, ADR-295 D18, how the ledger orders its bracket list (`spell` in `ledger.nika`, `Signature.written` in `ty.nika`), and the emitter's twin of the check, `emit_call_path_types`.
3. **Checks:** known defect, 14 `tests/compiler` filters, `it` contracts/units/ledger, clippy, fmt, pre-push (1146 expectations).
   - Wasted: the first clippy run (`head` hid its result) and the `nikaia-compiler --lib` run (0 tests).
   - Not repeated: pre-push and clippy ran before I took the `fmt` hunks out. After that I ran only build, `lower-std` and four filters, which the report's `Tests:` does not say.
4. **One change:** in builder.md, say to run `fmt` and drop its foreign hunks before the first cycle; that saves a whole cycle.
5. **Issue lacked:**
   - `broke I7`: the traced cause was not followed to its other forms: `emit_call_path_types`, and a method's brackets (`check_core_call_on_named_types`), both limited to one type parameter.
   - `knowledge: Lowering and lower-std | A ledger's bracket list held bounded type parameters first and the rest in order of first use, until a2f53f5b made it the written order.`
6. **Traps:**
   - `Fact: Lowering and lower-std | A new field on Signature touches six literals: ty, declared (2), ledger_items, keeps (2) and ledger, all .nika.`
   - `Fact: Probes | A brackets call is probed with a String literal argument too, since written types (::<String>) meet a &'static str and give NK1343.`
   - `Fact: Probes | A function that walks T::fields and has a second type parameter is broken without brackets too (prints 0 or NK1343), so keep it out of a brackets probe.`
7. **Work area:**
   - `Fact: Calls with type arguments | Key files: check_core_call_filled and signature_type_variables (check_core_call.nika), emit_call_filled and emit_call_path_types (emit_core_args.nika), emit_core_call (emit_core_calls.nika).`
   - `Fact: Calls with type arguments | Touched tests: nikaia test --both-settings --project tests/compiler --filter type_argument (11 passed) and --filter brackets (7 passed), 2026-12-25, a2f53f5b.`
