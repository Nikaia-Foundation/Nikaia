Result: done
Files: crates/nikaia-compiler/src/cexport.nika crates/nikaia-compiler/src/cexport_wasm_js.nika crates/nikaia-compiler/src/cexport_wasm_js_text.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/cexport.rs crates/nikaia-compiler/src/lowered/cexport_wasm_js.rs crates/nikaia-compiler/src/lowered/cexport_wasm_js_text.rs crates/nikaia-compiler/src/nikaia.proofs docs/specification/30-nikaia-tooling.md tests/compiler/tests/wasm_library_hands_back_a_buffer_after_a_pause.nika tests/compiler/tests/wasm_library_hands_back_a_buffer_after_a_pause.stdout
Commit: WebAssembly: a pausing entry point hands back a String, bytes or a list, allocated by the module and freed in done
Body: On wasm32 the _async form of a pausing entry point that gives a buffer or a list takes `int32_t *at, int32_t *len` (Rust names __nikaia_out_at/__nikaia_out_len, so a user parameter `len` cannot collide) instead of D6's out/cap/written. On completion the generated helper __nikaia_hand_over allocates through <prefix>_alloc, copies the bytes or the C records and writes offset and length. The .js $Scope.over() allocates the two slots, readOwned/readOwnedMany copy the result in done, and scope.free() calls <prefix>_free on it. A failed status or a cancel leaves the slot 0, so nothing is freed. Native and sync forms keep D6. No rt/ Rust was needed. There is no `?` buffer result variant in CxOut, so that clause had nothing to apply to. Spec Part III 15.3 updated (ADR-284 D16, D23, D24).
Fixes: #4337
Tests: new wasm_library_hands_back_a_buffer_after_a_pause passes under node (both settings) and fails on 949079a17 (empty output: node throws the "does not hand back across a pause yet" TypeError). With nap_free skipped it prints "memory grew after ten calls: true". --both-settings filters wasm, bind_js and c_library: 17 passed, including awaits_a_sleep, js_calls_its_entry_points and dts_declares_its_entry_points. Clippy and fmt are clean. pre-push expectations: 974 passed, 2 failed (a_moving_field_taken_out_of_a_parameter_still_keeps_it, let_moved_read_again); both fail the same way on the 949079a17 binary, so they are not this change.
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: WebAssembly: an async entry point can now hand back a String, Bytes or a list of records. The module allocates the result, and the .js copies and frees it when the Promise settles.
Issue: complete. It met I1-I13, and its decision settled the slot layout.
Owner: none
Friction: pre-push expectations was red on two move-check programs (a_moving_field_taken_out_of_a_parameter_still_keeps_it, let_moved_read_again) that fail on develop's 949079a17 binary too, which cost a re-run on the old binary to clear.
Comment: none
Disk freed: none (cache 1.3G, / 36G free of 252G, no new entry over 100 MB)
Reviewed: fa007330c0d169e584a21b653b2018b81bcebd48199ef10ca108cf39660e3064
Pushed: local b4cdf9c1734dc6a09daf21407d4346c16bb4e0cb
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDuaBq79iLDvmojLDGR
