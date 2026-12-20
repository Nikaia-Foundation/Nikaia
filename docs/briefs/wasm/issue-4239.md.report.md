Result: done
Files: crates/nikaia-compiler/src/cexport.nika crates/nikaia-compiler/src/cexport_wasm_js.nika crates/nikaia-compiler/src/cexport_wasm_js_text.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/cexport.rs crates/nikaia-compiler/src/lowered/cexport_wasm_js.rs crates/nikaia-compiler/src/lowered/cexport_wasm_js_text.rs crates/nikaia-compiler/src/nikaia.proofs docs/specification/30-nikaia-tooling.md tests/compiler/tests/wasm_library_js_streams_through_a_callback.nika tests/compiler/tests/wasm_library_js_streams_through_a_callback.stdout
Commit: A WebAssembly library's .js passes a JavaScript function where an entry point takes a callback
Body: For each callback shape, the generated library Rust (cexport.nika appends CxWasmJs.rust()) imports nikaia.__nikaia_back_N and exports __nikaia_back_N_at(), which returns the import's table address. The .js passes that address as the function pointer and a $BACKS slot as ctx. load()/init() instantiate with $IMPORTS. A throw, or an answer of the wrong type, sets scope.failed: later items return zero without calling back, and $call rethrows the error once the module returns. The .d.ts declares (a0: T...) => R. Spec Part III 15.3 names the form. No hand-written compiler Rust; the Rust added lives only in generated library code.
Fixes: #4239
Pushed: local 95222e154d1a01f01f5739a57a7a461410642c96
Tests: the new test wasm_library_js_streams_through_a_callback fails on the old binary (TypeError "does not cross yet", 4 occurrences in the .js) and passes now. nikaia test --both-settings --filter wasm_: 8 passed, 0 failed. lower-std fixpoint stable. nikaia fmt of the 3 .nika: no diff. pre-push.nika green (expectations: 972). Spec drift: none.
Gate: green
Deviation: The issue's "callback over Bytes" is tested as an entry taking data: Bytes whose callback lends (i64, i64), because CxLent has no Bytes shape (only Value, Choice, Text).
Found: none
Needs: none
Changelog: A WebAssembly library's .js takes a JavaScript function for a callback | An entry point with a fn(...) -> bool sync or fn(...) sync parameter now builds on wasm32. The .js calls the JavaScript function once per item, with the item decoded, and passes its answer back. A throw ends the call. The .d.ts declares the function type.
Issue: broke I5: the probe's `pub extern "C" fn words(...)` does not parse; the form that works is `pub extern fn words(text: ref String, each: fn(ref String) -> bool sync) sync`
Owner: none
Comment: none
Friction: none
Disk freed: none; target/nikaia-project-tests 2.1G, / 42G free, no new cache entry over 100 MB
Reviewed: 4c0974fe2fdc41cfa8a9694b6b0a9784805e39b3a38d731b81e27ede72308f85
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDuaBq79iLDvmojLDGR
Supervisor: 2026-12-20: auto-accepted (Result/Deviation as written)
