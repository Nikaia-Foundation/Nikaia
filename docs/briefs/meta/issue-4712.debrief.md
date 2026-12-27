1. **Cost:** waiting for rebuilds (one rebuild after a `.nika` change took about 25 minutes, not 20 s). Next came rustc's E0502 in the lowered `check_core_pilot.rs`, which was a missed NK2305, and then the intermittent `the_functions_of_a_struct_are_asked`.
2. **Looked up:** how walks and turns fit together (`check_program_turns`, `check_core_walk_owner`, `check_reflect_path`, the emitter's `unrolls_here`), and ADR-function-reflection-v1 D1.
3. **Checks:** build, `lower-std` fixpoint, clippy, fmt, `unproved.nika --check`, `warnings.nika`, pre-push, `test --known`, and the filters reflect, fields, result, functions, walk and kind.
   - **Wasted:** the separate `warnings.nika` run (pre-push runs it too), one parallel round that ran out of memory, and about five repeats of `--filter functions`, which left the cause unsettled.
4. **One change:** say in `builder.md` that pre-push already includes the warnings census, and that heavy checks run one after another.
5. **Issue:** `complete` by the rules, plus two facts I had to find:
   - `knowledge: Reflection | a walk is named by a string such as F, F::functions or F::result, and its turns are made in check_program_turns.`
   - `knowledge: Reflection | a new walked path needs both the checker (check_reflect_path, check_core_walk_headed) and the emitter (unrolled_owner, unrolls_here).`
6. **Traps:**
   - `Fact: Core | nikaia check does not show NK1343, which comes from rustc, so also run a probe with nikaia run.`
   - `Fact: Core | A refusal test needs an existing, even empty, .stderr before --bless.`
   - `Fact: Lowering | A length guard on a match arm inside a closure is not used by the prover (NK1313), while the same match in a named function is proved; the defect is reported as a Found of #4712.`
7. **Next builder, reflection:**
   - `Fact: Reflection | Key files are check_reflect_fn.nika, check_core_pilot.nika, check_program.nika and emit_misc.nika in crates/nikaia-compiler/src.`
   - `Fact: Reflection | Measure with nikaia test --both-settings --project tests/compiler --filter walk (163 passed, 80 of them taken from their last run, 2026-12-27, sources of 1b14f0f5), then kind, fields, result and reflect.`
