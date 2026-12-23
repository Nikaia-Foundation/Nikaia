Result: done
Files: crates/nikaia-compiler/src/emit_core_args.nika crates/nikaia-compiler/src/lowered/emit_core_args.rs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_nullable_view_crosses_into_the_packages_own_rust.nika tests/compiler/tests/a_nullable_view_crosses_into_the_packages_own_rust.stdout
Commit: emit: a declared function's `ref T?` takes `None` and an opened option, not `&Option`
Part: #4183
Changelog: A described or library function whose parameter is written `ref T?` now gets `None` for `null` and `x.as_ref()` for an owned `T?` (ADR-views-v5 D1); it was lent `&None`/`&x`, which rustc refused (NK1343).
Tests: a_nullable_view_crosses_into_the_packages_own_rust both settings ok (failed on 02d8a69a1: NK1343 expected Option<&Pair> found &Option<Pair>); --filter nullable 38 ok; --filter own_rust 4 ok
Gate: green
Reviewed: 00890724d67030c8af8364e6fe4552dba83040dd9198c5de704bee4e0f32f378
Pushed: local b2ffc55014fd61f07d56f042294b12ec502ba96b
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgjRw4muv7VDzhwED8
