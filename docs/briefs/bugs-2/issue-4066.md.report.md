Result: done
Files: crates/nikaia-compiler/src/check_core_comptime.nika crates/nikaia-compiler/src/check_facts.nika crates/nikaia-compiler/src/emit_contracts.nika crates/nikaia-compiler/src/emit_function.nika crates/nikaia-compiler/src/emit_holes.nika crates/nikaia-compiler/src/emit_misc.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_comptime.rs crates/nikaia-compiler/src/lowered/emit_contracts.rs crates/nikaia-compiler/src/lowered/emit_function.rs crates/nikaia-compiler/src/lowered/emit_holes.rs crates/nikaia-compiler/src/lowered/emit_misc.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia-std/src/runtime/nikaia.proofs tests/compiler/tests/a_comptime_string_parameter_is_read_as_a_view_of_text.nika tests/compiler/tests/a_comptime_string_parameter_is_read_as_a_view_of_text.stdout tests/compiler/tests/what_a_comptime_argument_reads_is_not_never_used.nika tests/compiler/tests/what_a_comptime_argument_reads_is_not_never_used.stderr tests/compiler/tests/what_a_comptime_argument_reads_is_not_never_used.stdout 
Commit: checker, emitter: what a comptime argument reads is not "never used"
Body: The probe `fn greet(comptime who: String, times: i64) -> String { return f"{who} x{times}" }` with `greet("ada", 2)` already prints `ada x2` (ADR-311 D1) on develop: "checker: a comptime String, Array[T] or Fixed of text is a view without ref" (the fix for #3719) made check_core_comptime_binding read the declared `String` as a view before crosses_as_fixed judges it (read from its diff, not run on its parent). a_comptime_string_parameter_is_read_as_a_view_of_text pins it. Beside it, three false rustc "never used" warnings are fixed: a function called only by the argument of a `comptime` parameter, and what that calls (emit_holes_built_at_build_time saw only declarations); a `comptime` read only in a hole or a block of another (folded_comptimes took the outer names only); a `comptime?` function or method whose every call takes a copy.
Fixes: #4066
Tests: what_a_comptime_argument_reads_is_not_never_used fails on NIKAIA_OLD (seven false warnings) and passes now, both settings; `nikaia test --both-settings --filter comptime` 56 passed; it comptime_item, build_time, units::emit 59 passed; lower-std fixpoint, cargo fmt, clippy green. The #4066 pin passes on NIKAIA_OLD too, as its probe does.
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A function that only the argument of a `comptime` parameter calls, a `comptime` read only in a hole or a block of another, and a `comptime?` function whose every call takes a copy are no longer warned "never used".
Issue: wrong I7: the suspected crossing check no longer refuses, the probe passes on develop since the fix for #3719
Friction: `nikaia test --bless` writes no .stderr for a program that only warns, and a test without one passes whatever it warns; an empty .stderr had to be made first
Disk freed: none
Reviewed: 7cddbb5c09809102c7b9db00213d7e53f875d64bc7f7e5c62447a7778ff8cc9e
Pushed: local 088d0be55e8cb029686fe222ccab9f998ec39cb1
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDu2vdXFhv7n2QcGAcj
