Result: partial
Files: crates/nikaia-compiler/src/emit_core_reads.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/emit_core_reads.rs tests/compiler/tests/a_view_of_interpolated_text_is_held.nika tests/compiler/tests/a_view_of_interpolated_text_is_held.stdout
Commit: A view of an `f"…"` kept in a `let` holds the text first
Body: `let line = f"a{n}\nb".lines().next() ?? ""` was rustc's E0716 (NK1343): the emitter binds a call's result before a view of it is kept, and took an interpolated text for a place that lives on. It makes a `String` for the statement as a call does. Met while building the registry's comparison of `reviewers.toml`.
Part: #5525
Changelog: A view of an interpolated text (`f"{n} b".lines().next()`, `.trim()`, `.split_once(" ")`) can be kept in a `let` or an assignment; it stopped as an internal compiler error.
Gate: green
Reviewed: 9cc48a9e677b11aa31564dbeef190a8d898a112f232fc99f308cf59562c6b460
Pushed: local b8a8c55108ec3e1d11b6cff8370c5d0c70532334
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDw69QkeTyDqdYwvAE5
