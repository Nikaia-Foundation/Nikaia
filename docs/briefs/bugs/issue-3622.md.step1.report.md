Result: done
Files: crates/nikaia-compiler/src/emit_core_args.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/emit_core_args.rs tests/compiler/tests/a_type_argument_with_a_cleanup_is_held_as_its_value.nika tests/compiler/tests/a_type_argument_with_a_cleanup_is_held_as_its_value.stdout
Commit: A type with a cleanup named as a call's type argument is held in its Cleaned, so raw::alloc[T] agrees with raw::PointerMut[T] (ADR-297 D1)
Part: #3622
Changelog: Fixed: `f[Res]()` and `raw::alloc[Res](n)` of a type with a cleanup built into Rust that refused it (NK1343, `CleanedSend<Res>` against `Res`).
Reviewed: f96475d3e5da96e37a18dc1be022dade2631b73225ed6b2dcc117c24852199eb
Pushed: local 00aafbe0175de91a52baca87ff3ba7742c74fa90
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
