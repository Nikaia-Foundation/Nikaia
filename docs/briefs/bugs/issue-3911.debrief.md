1. Most time went to four build cycles (old `lower-std`, build, new `lower-std`), 6 to 15 minutes each. One was avoidable: I treated any call to a function outside the package, such as `println(r.name)`, as storing its argument, and saw it only when rereading my diff. About 10 turns went on finding why `ref Bytes` behaved differently from `ref String`.
2. I had to look up where a `mut` place's lifetimes are decided: `places_of` (views.nika) for `stores`, `emit_store_nested` (emit_function.nika) for the signature, `stored_arguments` (buffers.nika) for the keep. Also ADR-views-v5 D2, D5 and D32.
3. Checks run: about 45 probes, `tests/compiler` by six filters, four packages, 264 `it` tests, clippy, pre-push. Wasted: the first filter round (repeated after the last edit) and the first test drafts with `ref String`, which `warnings.nika` refuses.
4. Brief: "when the issue's probe passes, vary declaration order, a loop, `ref Bytes` and a second file before pinning it." That led to the real defect here, and up front it would have put all shapes in the first build.
5. What the issue lacked:
   - `wrong I7`: the suspected cause in `places_stored_in` was already fixed by 258375e0d6.
   - `broke I7`: the failing shape with the struct declared after the list was not named.
   - `knowledge: Lowering and lower-std | A struct with only view fields is copies = true in the ledger, so lends_in answers false for it although the emitter lends it as &Row.`
6. Traps:
   - `Fact: Probes | Declare the list before the struct or text whose view goes into it, and once inside a loop; the other order hides lifetime and keep defects.`
   - `Fact: Probes | A new test that needs a written view field uses ref Bytes, since ref String draws NK1261 and warnings.nika refuses it.`
   - `Fact: Probes | A test can pass alone and be refused inside tests/compiler when its method name (put) also exists in another test file; use an unusual name.`
   - `Fact: Lowering and lower-std | nikaia fmt also rewrites old-shape if bodies in emit_function.nika and buffers.nika; diff against a formatted copy of HEAD and patch only your hunks onto HEAD's file before lowering.`
7. `Fact: Views and keeps | A mut place's stores come from places_of (views.nika), the signature's lifetimes from emit_store_nested (emit_function.nika), the keep from stored_arguments and field_origins (buffers.nika); nikaia lower F.nika shows all three.`
   `Fact: Views and keeps | nikaia test --both-settings --project tests/compiler --filter view runs 490 programs, all green on 2026-12-25 at ad9d0944.`
