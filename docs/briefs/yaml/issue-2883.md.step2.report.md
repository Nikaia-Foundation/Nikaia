Result: done
Files: crates/nikaia-std/src/compiler/emit_core_calls.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/emit_core_calls.rs crates/nikaia-std/src/grammar.rs tests/compiler/tests/a_text_stream_step_reads_its_positions_from_the_input_start.nika
Commit: `p.bytes()` of a grammar position reads the step's origin through `_state`, so an emitting action can read it (ADR-text-positions-v3 D11)
Body: `grammar::position_bytes(input, p)` borrowed `input` while an emitting action holds `input.state` for its `emit`s (rustc E0502 on `emit null_event(a.bytes() as u32)`). It now takes the origin from `_state`, which the backend binds in every action and which derefs to the parse context in both its forms. The test gains an emitting action that reads `a.bytes()`.
Part: #2883
Changelog: none
Reviewed: 08b5d7d270a29e656ad25d8e0bacef339858694a6e4e895153b8b26785c6cc90
Pushed: local 3fb10d8e4d475e590fe4f37333c5aa162c2f59df
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwSpspVvrTQMgwWNUS
