1. **Most turns:** designing how a callback crosses into wasm: a wasm import per callback shape, an exported `__nikaia_back_N_at()` that returns its table address, and `ctx` as a slot number. The second most was the test draft, which failed twice (`Bytes.to_text` drew NK1171, `char` drew NK1135) and needed the lower-std fixpoint run again after `lowered.rs` gained the re-export.
2. **Looked up:** the right syntax for an exported entry (`pub extern fn … sync`, not the issue's `pub extern "C" fn`). Also that `CxLent` lends only Value, Choice and Text, with no Bytes shape, and how `CxIn::Callback` is laid out in `cexport_wasm_js.nika`. The brief could have pointed at that arm and at `$call`/`load` in `cexport_wasm_js_text.nika`.
3. **Checks run:**
   - the issue's probe on the old binary;
   - lower-std on the old binary;
   - the build/lower-std cycle and its fixpoint;
   - the new test against the old binary (fails: "does not cross yet", 4 occurrences);
   - `nikaia test --both-settings` filtered to `wasm_` (8 passed);
   - `nikaia fmt` on scratch copies;
   - `pre-push.nika`;
   - the spec drift diff.

   None were wasted. The first test runs failed only on slips in my own test program.
4. **Change that would have saved the most:** the issue should carry a probe that parses, and should name the lent shapes a callback can take, so that "callback over Bytes" is not read as a Bytes lent shape.
5. **What the issue lacked:**
   - `broke I5`: the probe's `pub extern "C" fn words(...)` does not parse.
   - `wrong I5`: "a callback over Bytes" assumes a lent shape `CxLent` does not have; I tested it as a Bytes input with an (i64, i64) callback.
   - `knowledge: Core | a wasm32 cdylib calls a JS callback through a wasm import whose address (`f as *const () as usize`) serves as the C function pointer.`
6. **Traps for the next builder:**
   - `Fact: Lowering | adding a pub struct to a compiler .nika changes lowered.rs's re-export line, so the first lower-std after the build is not yet the fixpoint; build once more.`
   - `Fact: Core | lower-std rewrites crates/nikaia-compiler/src/nikaia.proofs after a compiler .nika change, and that file goes into the same commit (as in e4032d51).`
7. **Work area (WebAssembly library JS):**
   - `Fact: WebAssembly library JS | the generator is cexport_wasm_js.nika (steps and .d.ts) plus cexport_wasm_js_text.nika (the runtime: $Scope, $call, load/init); the end-to-end tests are tests/compiler/tests/wasm_library_js_*.nika, which need node and tsc (2026-12-20, 95222e15).`
   - `Fact: WebAssembly library JS | a callback that throws sets scope.failed, later items get zero without a call, and $call rethrows after the module returns (2026-12-20, 95222e15).`
