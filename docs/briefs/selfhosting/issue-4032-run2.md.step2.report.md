Result: done
Files: crates/nikaia-compiler/src/check_core_call.nika crates/nikaia-compiler/src/check_core_pilot.nika crates/nikaia-compiler/src/lowered/check_core_call.rs crates/nikaia-compiler/src/lowered/check_core_pilot.rs crates/nikaia-compiler/src/lowered.rs tests/compiler/tests/generic_constructor_takes_the_arguments_types.nika tests/compiler/tests/generic_constructor_takes_the_arguments_types.stdout tests/compiler/tests/grammar_entry_without_a_type_is_called.nika tests/compiler/tests/grammar_entry_without_a_type_is_called.stdout
Commit: check: a generic struct's constructor takes its arguments' types, and an entry without a type hands back nothing
Body: Two refusals the compiler's own grammar met. `Pair(value, 1)`, the constructor `fn new(value: T, ..) -> Pair[T]`, was typed `Pair[$T]` whatever it was handed, where a generic function's result takes what the arguments bind: NK1245 where a field of it was read, or where an arm of a `match` was held to another arm's `Pair[A]`. And the call of an `entry rule` without a declared type had an unknown type (NK1245) instead of none, so it could not be written as a statement.
Part: #4032
Tests: generic_constructor_takes_the_arguments_types, grammar_entry_without_a_type_is_called (both refused with NK1245 on the compiler before the fix)
Gate: green
Changelog: Fixed: `Pair(value, 1)`, the constructor of a generic struct, has its arguments' types, and an `entry rule` without a type can be called as a statement; both were NK1245.
Reviewed: 418e74c1bf4ce76d0c2ce0a8423b155617034c8331e32e360e486e5da0f6724d
Pushed: local dd169f8c39ac5fcfd235bfb9bcad1d5c1135af84
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtgiwyAuS2FF64javP
