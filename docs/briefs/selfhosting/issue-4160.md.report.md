Result: done
Files: crates/nikaia-compiler/src/modules.nika crates/nikaia-compiler/src/lowered/modules.rs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia/src/modules.rs crates/nikaia/src/emit/mod.rs tests/compiler/tests/main_is_written_only_from_the_entry_file.nika tests/compiler/tests/main_is_written_only_from_the_entry_file.stdout
Commit: Emitting a program's units: order, entry, refusal line and source map move into modules_emit_reading
Body: modules_emit_reading (modules.nika) now chooses checked/unchecked trust, orders the own units by size, sends them to the host's emit_all (only proofs::in_parallel) with the entry flag at == 0 (ADR-303 D4), takes each unit's ModulesUnitEmitted (rust, map entries, checks, published names, refused_at, error), places the map and the checks, collects the published names, and renders the refusal's line through render_refusal (ADR-171 D2). It returns ModulesEmitted. EmitHost in modules.rs loses map/published/ahead/emit_ahead and keeps only the hand-through calls. SourceMap gains into_parts/from_parts. New test main_is_written_only_from_the_entry_file. Rust added (ADR-platform-layer-v1 D2): emit_all, render_refusal, fail, trust_checked/trust_unchecked, has_own_checked, is_collecting, unit_items, SourceMap::into_parts/from_parts.
Fixes: #4160
Tests: lower-std is clean on the old and new binaries, and the fixpoint holds (only lowered/modules.rs and lowered.rs changed). With --both-settings, main_is_written_only_from_the_entry_file, abort_a_panic_in_a_task_body_names_its_line, an_overflow_in_a_chain_names_the_line_of_its_operation, one_line_of_a_mapped_file_handed_back_keeps_the_mapping, outside_data_of_a_dependency_is_untrusted_at_the_call and async_binding_refusal_stands_at_its_let all pass. The new test also passes on the unfixed binary because this is a refactor with no change in behaviour. clippy -D warnings is clean. cargo test --lib emit:: passes 1 and modules:: has 0 tests. cargo fmt and pre-push pass.
Gate: green
Deviation: the four To build items are one commit, because items 1-4 share the one host trait rewrite and the steps in between would not build alone.
Found: none
Needs: none
Changelog: Compiler: the order of a program's units, the entry flag, the refusal's line and the placing of the source map and published names are now chosen in Nikaia (modules_emit_reading); the Rust host only emits a unit and runs them in parallel.
Issue: wrong estimate: "about 120 lines leave" the Rust, but modules.rs went +133/-122 and emit/mod.rs +18. The decisions left the Rust, but the hand-through methods and the conversion of the ModulesUnitEmitted record cost about as many lines as the removed logic.
Comment: #557 Rust added in #4160 as hand-through (ADR-platform-layer-v1 D2): EmitHost::emit_all (proofs::in_parallel only), render_refusal, fail, trust_checked/trust_unchecked, has_own_checked, is_collecting, unit_items; SourceMap::into_parts/from_parts in emit/mod.rs.
Friction: none
Reviewed: 26aa94c4a308418a30d2c34187622140025ed28502c87c58fe8d37d18446915b
Pushed: local 2dc5626d769adb99afe1cc1dd60423b448d2d98f
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgjRw4muv7VDzhwED8
Disk freed: none; target/nikaia-project-tests 1.3G, / 41G free, no new cache entry over 100 MB
Supervisor: 2026-12-19: auto-accepted (Result/Deviation as written)
