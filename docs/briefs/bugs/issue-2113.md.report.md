Result: done
Files: crates/nikaia-std/src/compiler/check_core_call_on.nika crates/nikaia-std/src/compiler/check_decls.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_core_call_on.rs crates/nikaia-std/src/compiler/lowered/check_decls.rs tests/compiler/tests/code_has_no_methods.nika tests/compiler/tests/code_has_no_methods.stderr
Commit: A method call on code, a std type's constructor too, is refused as NK1171 before rustc
Body: Probe `fn main() throws { let mut left = String.with_capacity(64) ... }` gave NK1343 (rustc: no method `with_capacity` on fn item `Text::new`) on HEAD 0cdb02698; Part III C.1 says a program the checker accepts must not fail in rustc. Traced cause, two parts: `function_as_a_value` (check_decls.nika) typed a type's name as its constructor `T::new` only for the program's own types, so `String`/`Vec` as a value was Ty::Unknown; and `check_core_call_on` (check_core_call_on.nika) returned Unknown with no finding for any receiver without a ledger name, Ty::Fn included. Now a std type's name (no fn of that name, a library type or a Part I type) is typed as its `T::new` constructor, and the new `check_core_call_on_code` refuses a method on a Ty::Fn receiver with NK1171 (help: call the constructor, `String(capacity: n)` is #2114's form, or write `T::x`). Side gain: `make(String)` to a `fn() -> String` parameter, rustc `Text is not a future` on HEAD, now runs.
Fixes: #2113
Pushed: local c1502406809d314c1c49b12caf505d0d59bb7dad
Tests: new code_has_no_methods (NK1171 x2) failed on $NIKAIA_OLD (NK1245 `twice.clone()`, no NK1171), green on the new binary --both-settings; 16 neighbours (code values, constructors, type-as-value: a_call_of_code_*, local_fn_value_in_map*, room_held_ahead_by_the_constructor, std_code_value_dropped, type_as_argument_value_refused, ...) green --both-settings; lower-std fixpoint clean; clippy clean; pre-push green
Gate: green
Deviation: none
Found: a method call on a lambda with an open parameter passes the checker and fails in rustc: `fn main() throws {\n    let h = fn(a) { a + 1 }\n    let y = h.nope()\n}` gives NK1343 "no method named `nope` found for closure" on the new binary, should be NK1171 (Part III C.1); traced: the lambda's type is Ty::Unknown (not Ty::Fn), so check_core_call_on's `!has_name` branch fails open; settling it needs the lambda value typed as code even with open parameters (also `h(1)` draws NK1245 there)
Needs: none
Changelog: A method call on code, such as `String.with_capacity(64)` (the constructor `String`, not the type) or `f.clone()` on a named function, is refused by the checker as NK1171 instead of failing in rustc; a std type named as a value is typed as its constructor.
Issue: complete
Friction: none
Disk freed: none (target/nikaia-project-tests 560M, 18G free, no new entry over 100 MB)
Reviewed: 6f611fc779f12b795d754e8ed7d608863b9f3afbb6bc16bac6d4c570e9132636
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
