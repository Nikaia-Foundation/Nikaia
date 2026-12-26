Result: partial
Files: crates/nikaia-compiler/src/cexport.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/cexport.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/c_library_lends_bytes_without_a_copy.nika tests/compiler/tests/c_library_lends_bytes_without_a_copy.stdout
Commit: A library's entry point lends the bytes it only reads, without copying them first
Part: #4750
Body: the C wrapper built a `Bytes` (an allocation and a copy) from the caller's bytes and then lent it to a function whose lowered parameter is `&[u8]`. It now hands on the caller's own run where the ledger says the parameter is lent and nothing of it is kept (ADR-284 D5, D19); a kept one is copied as before.
Tests: c_library_lends_bytes_without_a_copy fails on the compiler before (copies 1, 1), passes after; 4 c_library and 16 wasm_library tests pass
Gate: green
Changelog: A library's entry point no longer copies the `Bytes` it only reads: the caller's buffer is lent to the function, native and in WebAssembly; one that keeps its bytes still has a copy of its own.
Reviewed: 9a75ccea5614e519a0ec9eb3ca468be6313b2db4ed9a29eb8082ad82735bc7ea
Pushed: local deae8e32e75474f5fbc646990ce23c2d51108c84
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
