Result: partial
Files: crates/unsafe/host-random/Cargo.toml crates/unsafe/host-random/Cargo.lock crates/unsafe/host-random/README.md crates/unsafe/host-random/src/lib.rs crates/nikaia-std/src/lib.rs crates/nikaia-compiler/src/cexport_wasm_js.nika crates/nikaia-compiler/src/cexport_wasm_js_text.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/cexport_wasm_js.rs crates/nikaia-compiler/src/lowered/cexport_wasm_js_text.rs tests/compiler/tests/wasm_library_grammar_runs_under_node.nika tests/compiler/tests/wasm_library_grammar_runs_under_node.stdout tests/compiler/tests/wasm_library_exports_its_entry_points.nika tests/compiler/tests/wasm_library_exports_its_entry_points.stdout
Partial: Cargo.lock crates/nikaia-std/Cargo.toml
Commit: A WebAssembly library takes its random bytes from the host: env.nikaia_random, supplied by the .js
Part: #276
Changelog: A `wasm32-unknown` library imports `env.nikaia_random(ptr, len)`, which its generated `.js` supplies with `crypto.getRandomValues` (at most 65536 bytes a call): getrandom's custom backend, in the new unsafe crate `host-random` (ADR-218, ADR-platform-layer-v1), so a grammar's `ahash` keys are random per instance.
Reviewed: 77a0c9d3bcde454335c7b680b0a10c6dbc1236647162ea2a8af2977f368dc473
Pushed: local ad1bcb6521bdd72ce2898471ce60ae1f951044ff
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDuaBq79iLDvmojLDGR
