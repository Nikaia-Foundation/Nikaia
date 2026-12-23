1. **Cost:** time went to one background batch that hit its one-hour limit. I ran `nikaia check` on every file matching `simd::splat`, including the compiler's own sources, where it stands only in comments and name strings. The most reading went into how open numbers are decided (`check_numbers3/4/5.nika`).
2. **Looked up:** ADR-377 D7, the open-number machinery (`open_number_cast`, `numbers_typed_by_their_uses`, `constant_fits`), and where `FactNarrowing::IntoLanes` is recorded and emitted.
3. **Checks:** useful were the probes on the old binary, the fails-before run, 44 SIMD/splat/lane tests at both settings, clippy, 10 `it` tests and pre-push (991 expectations). Wasted was `nikaia check` on the compiler sources, stopped partway and not rerun.
4. **One change:** `builder.md` should say to check only programs that call the changed form, never `crates/nikaia-compiler/src/*.nika` one by one, since `lower-std` already covers them.
5. **Issue lacked:**
   - `wrong I7`: the suspected cause (cast chosen from `i64`, narrowed `i32` missed) was false. The checker recorded no conversion for an open number.
   - `wrong I7`: the `byte` line fails under a plain `nikaia run` too. Without it the loop ran only because rustc inferred `i8`.
   - `knowledge: Core | A splat's conversion is recorded by the checker (check_core_splat_narrowed, FactNarrowing::IntoLanes); the emitter only writes what is recorded.`
6. **Traps:**
   - `Fact: Core | nikaia check on single files of crates/nikaia-compiler/src can use up an hour over a handful of files; lower-std already checks them.`
   - `Fact: Core | A checker rule that skips open numbers (open_numbers_in(..).len() > 0) leaves their type to rustc, which can compute them in the wrong width; ask with number_asked or convert with open_number_cast.`
   - `Fact: Core | nikaia fmt re-indents an old broken-if body in check_numbers3.nika; put that hunk back by hand before committing.`
7. **Next builder, SIMD lanes:**
   - `Fact: SIMD lanes | Key files: check_core_call.nika (check_core_splat_*), check_simd.nika, check_numbers3.nika (numbers_typed_by_their_uses), emit_core_calls.nika (IntoLanes).`
   - `Fact: SIMD lanes | nikaia test --both-settings --project tests/compiler --filter simd --filter splat --filter lanes: 44 passed (2026-12-22, dad9f4e9b).`
   - `Fact: SIMD lanes | A splat of a declared integer of another type than its lanes, or of an untyped integer into f32 lanes, still ends in NK1343 (2026-12-22, dad9f4e9b).`
