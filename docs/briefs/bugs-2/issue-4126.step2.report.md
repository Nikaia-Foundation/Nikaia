Result: partial
Files: crates/nikaia-compiler/src/check_core_call_on.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_call_on.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/known/an_untyped_number_takes_another_integer_type_from_a_method_argument.nika tests/compiler/tests/known/an_untyped_number_takes_another_integer_type_from_a_method_argument.stdout tests/compiler/tests/an_untyped_number_takes_another_integer_type_from_a_method_argument.nika tests/compiler/tests/an_untyped_number_takes_another_integer_type_from_a_method_argument.stdout
Commit: An untyped number's method is the one of its argument's integer type (ADR-285 D2)
Body: The call was checked as `i64`'s and the argument only asked the number for its type afterwards, so the argument and the result were still held to `i64`. Once the arguments are checked, an argument of another integer type now switches the call to that type's ledger entry (check_core_call_on_open_self_type). A type without the method is refused as on a typed number (NK1210). A receiver that is typed already (`(s + n).wrapping_add(x)` with `n: i64`) is no longer asked for the argument's type (a false NK1200 since the fix of #3623).
Part: #4126
Tests: green
Gate: green
Changelog: An untyped number whose method is given a `u8`, `u32`, `u64` or `i32` (`sum.wrapping_add(x)`) takes that type from the use, its result too, instead of an internal compiler error (NK1343) or a refusal against `i64` (NK1102).
Reviewed: ae2dbd251d522162b3e47414c11fa0b20271a5191b056a554bc27ffe215fdc99
Pushed: local 00f87a2c6498adcc50f74462db03c492c11c7c8a
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDu2vdXFhv7n2QcGAcj
