Result: done
Files: crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/nikaia.proofs
Commit: lowered.rs: index the cexport_wasm_js modules lower-std writes (CxWasmJs was not in scope)
Body: the merge left lowered.rs without cexport_wasm_js and cexport_wasm_js_text; lower-std regenerated it
Pushed: local fa0a0ef0e5ec421203ac04b4482bdf1469c26945
Tests: cargo build --profile fast -p nikaia green; lower-std fixpoint
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Friction: none
Disk freed: none
Reviewed: 1ca58137cfbc589c413584a22588cfa4d6beb5eea10096db945b20932cef2c65
Attribution:
Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDuaBq79iLDvmojLDGR
