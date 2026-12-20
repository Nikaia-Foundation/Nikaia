Result: done
Files: crates/nikaia-compiler/src/cli_commands.nika crates/nikaia-compiler/src/project_drive.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/cli_commands.rs crates/nikaia-compiler/src/lowered/project_drive.rs crates/nikaia/src/main.rs crates/nikaia/tests/it/c_library.rs tests/compiler/tests/bind_js_writes_the_wasm_librarys_js_and_dts.nika tests/compiler/tests/bind_js_writes_the_wasm_librarys_js_and_dts.stdout
Commit: nikaia bind js writes the WebAssembly library's .js and .d.ts
Body: cli_commands_bind_refusal lets `js` through and names it among the built languages; a new cli_commands_bind_target_refusal (called first in the drive) refuses `bind js` on a build for another machine, naming `target = "wasm32-unknown"` in `[build]` or `--target wasm32-unknown` (the builder's choice of item 1: the manifest's target is not replaced silently); the drive prints `binding:` for the .js and .d.ts it writes beside the .wasm (generator of #4150 untouched, its header already carries the ledger digest); `nikaia bind --help` (clap doc in main.rs, text only) names java and js; c_library.rs's cobol refusal assertion follows the new text.
Fixes: #2207
Tests: new bind_js_writes_the_wasm_librarys_js_and_dts passes, and fails on $NIKAIA_OLD (bind js refused: not built); --filter bind_ and a_binding_carries 5 passed; it c_library::python_calls 1 passed; cargo fmt, clippy -D warnings clean; lower-std fixpoint; pre-push expectations: a_moving_field_taken_out_of_a_parameter_still_keeps_it and let_moved_read_again red, red on $NIKAIA_OLD too (develop's, not this change)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: `nikaia bind js` writes the WebAssembly library's `<package>.js` and `<package>.d.ts` beside its `.wasm` (ADR-284 D26); on a build for another machine it is refused, naming `target = "wasm32-unknown"`.
Issue: complete
Friction: pre-push's expectations step is red on two tests develop already fails (a_moving_field_taken_out_of_a_parameter_still_keeps_it, let_moved_read_again)
Disk freed: none (target/nikaia-project-tests 2.4G, / 39G free, no new entry over 100 MB)
Reviewed: 0b6d0ede046030bc0f87c0997548732fced411769fa54eeaa13ac5a3e010e322
Pushed: local 0c1d15a4c9c98aa40a5d89a90de62b7755d23d2e
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDuaBq79iLDvmojLDGR
