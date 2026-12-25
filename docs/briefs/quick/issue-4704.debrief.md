1. **Most turns or time:** three full `lower-std`/build cycles, plus one `lower-std` I ran on a file `nikaia fmt` had rewritten. About six rounds went on repairing my own probe matrix (`ref i64`, `len()` on text, `HashMap` without its module, a `sed` that changed a struct field).
2. **Looked up:** how a checked `Ty` becomes Rust text (`tier_written_type`, `emit_core_ty`, `emit_code_part`), where a `let`'s lambda gets its type (`check_core_stmt_code_parameter`), and ADR-views-v5 D17.
3. **Checks:** the probe matrix on old and new binaries, five test filters on both settings, clippy, a hash fixpoint check and pre-push (1012 expectations). Wasted: one test round with `--skip`, which `nikaia test` refuses, and a `nikaia-compiler --lib` run with 0 tests. After the last guard I reran only `let_lambda` and pre-push; I did not re-count the unproved ledger.
4. **One change:** `builder.md` should say to run `nikaia fmt` on a copy and compare only your own hunks. It should also drop the `--skip` advice.
5. **Issue:**
   - `broke I7`: the cause was probed in one form only; bodies reading `e.n`, view results, `throws`, path callees and generic callees failed too.
   - `wrong I1`: it says the probe moves from `known/`, but I found no such probe on this HEAD. The rule number is my best guess.
   - `knowledge: Lowering | emit_code_part writes a parameter of a fn type, so a closure's parameter spelled through it matches the callee's bound.`
6. **Traps:**
   - `Fact: Core | nikaia test has no --skip flag; use --filter alone.`
   - `Fact: Probes | Text has no len() (NK1383) and ref i64 is refused (NK1257); in a probe, count text with s.bytes().count().`
   - `Fact: Lowering | A Rust closure cannot tie its result's lifetime to its argument; pass it through a local fn whose bound says so (emit_flow_lending).`
7. **Same work area:**
   - `Fact: Lambdas bound by let | Key files: check_core_stmt.nika (check_core_stmt_let, check_core_stmt_code_parameter), check_core_ops.nika (check_core_ops_closure), emit_core_flow.nika (emit_flow_typed_names, emit_flow_lending).`
   - `Fact: Lambdas bound by let | Check with nikaia test --both-settings --project tests/compiler --filter lambda: 106 passed, 2026-12-24, before the last guard of 91bce855.`
   - `Fact: Lambdas bound by let | A let-bound lambda that changes a capture is refused with NK2101, while the same lambda written in the call builds (2026-12-24, 91bce855); I did not settle whether that is by design.`
