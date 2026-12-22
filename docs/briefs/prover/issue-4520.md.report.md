Result: done
Files: crates/nikaia-compiler/src/package_graph.nika crates/nikaia-compiler/src/lowered/package_graph.rs crates/nikaia-compiler/src/lowered.rs
Commit: package_graph: prove the graph's 11 index reads where their values arrive
Body: bounds_graph checks once at entry that words and programs have the same length (an empty graph otherwise: its caller is the Rust host, which proves no precondition, and an assert there lowered to `();` with unchecked reads); the readers pass guards a port's place against readers.len(); bounds_graph_trace checks at entry that fixed and readers run with places and files with programs, walks places by index (0..<places.len(), shown as a filter, same ascending order as the set), and guards a port's or reader's program index. The empty graph moved into graph_empty().
Fixes: #4520
Pushed: local 7918761d226275a09273b36c8644134d41226fb7
Tests: unproved.nika --check --package crates/nikaia-compiler/src no longer lists package_graph.nika (it still lists bounds_walk.nika overflow 148/147, cexport.nika, cexport_wasm_js.nika, fold_bound.nika, package_plan.nika, from other commits, files untouched here); tests/compiler --both-settings --filter bounds_graph (2) and --filter bounds_trace_shows (4) ok; pre-push green incl. expectations (976) and warnings; clippy -p nikaia-compiler clean
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none (no behaviour change: the graph trace prints the same; its index reads are proved)
Issue: complete
Comment: none
Friction: lower-std left 45 deleted lines in crates/nikaia-compiler/src/nikaia.proofs that I cannot tie to package_graph; left uncommitted
Disk freed: none (cache 1.7G, disk 9.9G free)
Reviewed: 8340df7e421e89dc34ff61eb892f8994f8a49f76cf74c475582a1198e75ec1b1
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfkyvaANYaLDjyWFkZ
