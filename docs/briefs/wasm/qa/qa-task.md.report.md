Result: done
Files: crates/nikaia-compiler/src/cexport.nika crates/nikaia-compiler/src/cexport_wasm_js.nika crates/nikaia-compiler/src/cexport_wasm_js_text.nika crates/nikaia-compiler/src/check_extern.nika crates/nikaia-compiler/src/check_pauses.nika crates/nikaia-compiler/src/emit_build.nika crates/nikaia-compiler/src/emit_core_calls.nika crates/nikaia-compiler/src/ledger.nika crates/nikaia-compiler/src/project_drive.nika crates/nikaia-compiler/src/render.nika crates/nikaia-compiler/src/nikaia.proofs crates/nikaia-compiler/src/lowered.rs docs/warnings.baseline crates/nikaia-compiler/src/lowered/cexport.rs crates/nikaia-compiler/src/lowered/cexport_wasm_js.rs crates/nikaia-compiler/src/lowered/check_pauses.rs crates/nikaia-compiler/src/lowered/emit_build.rs crates/nikaia-compiler/src/lowered/emit_core_calls.rs crates/nikaia-compiler/src/lowered/ledger.rs crates/nikaia-compiler/src/lowered/project_drive.rs crates/nikaia-compiler/src/lowered/render.rs 
Commit: nikaia fix on the files the batch left above docs/warnings.baseline (NK1261 redundant ref, NK1350 needless clone); census lowered
Body: the batch added cexport_wasm_js.nika and edits to ledger, check_pauses, check_extern, cexport, emit_build, emit_core_calls, project_drive, render that carried new NK1261/NK1350 warnings; nikaia fix removed them (whole files), lower-std re-run to a fixpoint, census lowered with --update.
Pushed: local 705bed6ff3ab358145d5655bd3c233ae3cdf7b50
Tests: warnings.nika green on the compiler tree; tests/compiler --filter wasm 20 ok; lower-std fixpoint
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Friction: qa-input.txt lists only the first 49 sites, not the 11 files above the census; a full warnings run (minutes) shows them
Reviewed: 4e5215adb7d3e49979770f1456f2dc76035bbd958065d95e9f0bc91c9c3b83d2
Attribution:
Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDuaBq79iLDvmojLDGR
