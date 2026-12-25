1. **Cost:** most time went to the build cycles: three `lower-std` and build cycles, one lost to an NK2105 in my own edit, plus a re-lowering to split two fixes that share one `LOWERED_DIGEST`. Most turns went to reading `text_tiers.nika` (15,087 lines) and to about 70 probe programs.
2. **Looked up:** that `method_kinds` and `call_kinds` treat function values differently, that the tier pass sees only `std`'s ledger, and where a call through a function field is emitted (`emit_core_reads.nika`).
3. **Checks:** probe matrix on old and new binary, `--known`, 1374 programs at both settings, 218 `it` tests, clippy, pre-push. Wasted: one matrix run on a stale binary after the failed cycle, and one `--known` run plus one filtered test run while my own library file was refused (NK2605).
4. **One change:** the cycle in `builder.md` should stop when the first `lower-std` reports an error, instead of building anyway.
5. **Issue lacked:**
   - `knowledge: Lowering | A call through a function field, s.run(x), is parsed as a MethodCall, so each pass must look the field up itself.`
   - Otherwise `complete`: the suspected cause and file were right.
6. **Traps:**
   - `Fact: Tests and the gate | A refused file in tests/compiler/src fails every program of the package, and nikaia test --known then reports 0 passing, so check the library first.`
   - `Fact: Lowering | Two fixes meant as two commits share LOWERED_DIGEST in lowered.rs, so set one's .nika edits aside and run lower-std before committing the other.`
   - `Fact: Lowering | nikaia fmt on text_tiers.nika also rewrites its pre-#4100 if heads, so keep only your own hunks.`
7. **Same area** (the brief named no topic section):
   - `Fact: Function values | A call through a function value is handled in method_kinds and call_kinds (text_tiers.nika), lent_to_a_mut_parameter (check_references.nika), emit_core_reads.nika for a field and emit_core_calls.nika for a let.`
   - `Fact: Function values | view_changes.nika misses changes made through a function field or parameter: NK1343 instead of NK2305 (probed 2026-12-24, before 6f9b60e8 was committed).`
   - `Fact: Function values | The text-tier pass reads no dependency ledger, so a dependency's fn(mut String) field still gives NK1343 for a literal's binding (2026-12-25, binary of 6f9b60e8).`
