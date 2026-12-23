Result: done
Files: crates/nikaia-compiler/src/check_core_stmt.nika crates/nikaia-compiler/src/lowered/check_core_stmt.rs tests/compiler/tests/a_text_read_past_a_jump_is_compared_with_a_string.nika tests/compiler/tests/a_text_read_past_a_jump_is_compared_with_a_string.stdout
Partial: crates/nikaia-compiler/src/check_flow.nika crates/nikaia-compiler/src/lowered/check_flow.rs
Commit: fix: a text read past a jump is compared with a String through its reference
Part: #4654
Body: `let held = m.get(k) ?? return` binds the reference a std read lends; comparing it with a `String` wrote `&Text == Text`, which rustc refused (NK1343). The checker now remembers such a `let` and compares through `*`.
Gate: green
Changelog: A text read with `get(..) ?? return` compares with a `String`.
Reviewed: 6d91d98545292518629174494dcd95e3728f6ebb8ba902b779caab25c5e12e57
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhePpfb767QBfML149Y
