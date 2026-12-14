Result: done
Files: crates/nikaia-std/src/compiler/check_core_places.nika crates/nikaia-std/src/compiler/check_facts.nika crates/nikaia-std/src/compiler/emit_core_calls.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_core_places.rs crates/nikaia-std/src/compiler/lowered/check_facts.rs crates/nikaia-std/src/compiler/lowered/emit_core_calls.rs crates/nikaia-std/src/grammar.rs tests/compiler/tests/a_text_stream_step_reads_its_positions_from_the_input_start.nika tests/compiler/tests/a_text_stream_step_reads_its_positions_from_the_input_start.stdout
Commit: A `@text` grammar's `p.bytes()` counts from the input's start in every `@stream` step, not from the step's window (ADR-text-positions-v3 D11)
Body: In a `@stream` walk the later items are parsed in steps over a window whose `origin` `grammar::position` takes off, so `here.bytes()` in such a step counted from the window: `0 0 3 0 3 3 6 6 9` where a plain grammar's `here` gives `0 0 3 3 6 6 9 9 12`. The checker now marks `p.bytes()` of an input position in an action (`pos_input_bytes`, as `pos_input_scalars`), and the emitter writes it as `grammar::position_bytes(input, p)`, the offset plus the window's origin. Found on the way to marking yaml `@text` (#2883): its events stream test gave the second document's spans short by the first's length. Rust added: `nikaia_std::grammar::position_bytes`, three lines beside `position_scalars` (for #557 / #125).
Part: #2883
Changelog: A `@text` grammar's positions read with `p.bytes()` in a `@stream` walk count from the start of the input, also in the later steps.
Reviewed: 6d483d583beb4f99685a38367ba8a01097ec1856e76302d8d6af3851e3a5327b
Pushed: local e62a99fe46948f0eed4e060a474c98783d2322ca
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwSpspVvrTQMgwWNUS
