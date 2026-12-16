Result: done
Files: crates/nikaia-compiler/src/emit_core_args.nika crates/nikaia-compiler/src/lowered/emit_core_args.rs crates/nikaia-compiler/src/lowered.rs tests/compiler/tests/a_call_with_brackets_lends_its_arguments.nika tests/compiler/tests/a_call_with_brackets_lends_its_arguments.stdout
Commit: A call whose brackets fill a type no argument names lends its arguments as the plain call does
Body: `f[T, U](x)` with a `U` no value parameter names went through `emit_call_filled`, which wrote each argument with a bare `emit_expr`: a lent parameter got no `&` and a `mut` one no `&mut`, and rustc refused the call (NK1343). It now sets `walk.path_types` and writes the call through `emit_core_call_inner`, as `path::f[T](…)` already did. Found on the way to #3960 (`size[Shelf[String], String](s)` of its Done when).
Part: #3960
Tests: new tests/compiler/tests/a_call_with_brackets_lends_its_arguments (--both-settings) passes; run on $NIKAIA_OLD it failed (NK1343 Expected reference `&[i64]`, Expected mutable reference `&mut List<_>`)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A call that names a type no argument says, `count[i64, String](v)`, lends its arguments as the plain call does instead of reaching rustc with them by value.
Issue: complete
Friction: none
Reviewed: e5275fab91272b079043de1349b90d86d6337ff0372badb36f9c34035736ac31
Pushed: local a591691b92fcec79cf56de78161c82fa0bb904c8
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR6RDY3EtrD4ZRK99tJ
