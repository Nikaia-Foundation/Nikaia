1. **Most cost:** reproducing the 414 errors without a 20-minute `lower-std`. I had to find the leftover `main.rs` in the user cache and work out the rustc flags. The first try drew E0463 because it lacked the host `-L dependency=` path. After that, judging the design (literal fix or pruning) and reading the comptime files took most of the remaining turns.
2. **Looked up:** where the sub-program is assembled (`comptime_tree.nika` `comptime_lowered_units`, `comptime_dependency_modules`) and where its key is formed (`comptime_bundle.nika:867`). Also the emitter's `use std::X` → comment rule (`emit_item.nika`, `is_std`), how `sysroot.rs` `dependency_ledgers` handles packages, and ADR-321 D4.
3. **Checks:** one rustc `--emit=metadata` run on the kept `main.rs` (about 34 s), which split the 414 errors into root causes and cascades. That one was useful. Reading `names.nika` to size a pruning walker was partly wasted, because I stopped anyway.
4. **Change:** an issue that orders a compile fix for a build-time run should say what the run's key covers and what each later `lower-std` will cost. Better still, builder.md could name the kept `main.rs` path and the rustc command that repeats the check in 30 s.
5. **What the issue lacked:**
   - `rules-gap`: what fixing the errors costs every later `lower-std` (whole-text key, rerun on each compiler edit).
   - `broke I7`: it treats `strip_suffix` E0277 as a cause, unmarked; it is a cascade of unresolved `logic::` (the same line compiles in `lowered/bounds_walk.rs:1477`).
   - `knowledge: Lowering | the build-time sub-program's leftover main.rs stays at ~/.cache/nikaia/build-time/comptime/<key>/main.rs and can be type-checked with rustc alone.`
6. **Traps:**
   - `Fact: Lowering | rustc on a kept comptime main.rs needs -L dependency= of both the bundle's deps and target/nikaia-project-tests/rlib/<hash>/debug/deps, else E0463.`
   - `Fact: Lowering | the comptime sub-program is lowered as a non-std program, so a compiler unit's use std::node_id/runtime becomes a comment and those paths draw E0433.`
7. **Work area (build-time values):**
   - `Fact: Build-time values | the key is comptime_bundle_digest of the whole sub-program text plus toolchain, stamp, level and arch (comptime_bundle.nika:867, 2026-12-13, dfb16734ac), so any compiler edit invalidates a compiler-package value.`
   - `Fact: Build-time values | rustc --emit=metadata of the 9.3 MB compiler sub-program took about 34 s and gave 414 errors (logic 302, node_id 65, json 35, runtime 2, hash 4, cascades 6), measured 2026-12-13 at dfb16734ac.`

The 300 s and 750 s figures in my report come from the issue; I did not measure them.
