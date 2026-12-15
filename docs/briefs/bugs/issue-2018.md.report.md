Result: done
Files: crates/nikaia-std/src/compiler/check_core_args.nika crates/nikaia-std/src/compiler/check_facts.nika crates/nikaia-std/src/compiler/emit_core_args.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_core_args.rs crates/nikaia-std/src/compiler/lowered/check_facts.rs crates/nikaia-std/src/compiler/lowered/emit_core_args.rs tests/compiler/tests/generic_fn_value_lent_text.nika tests/compiler/tests/generic_fn_value_lent_text.stdout
Commit: A named function handed to a generic fn(T) parameter binds T to the type it wrote
Body: Reproduced on HEAD 3978da95: `gen(eat, make())` lowered to `r#gen(&mut async |__nikaia_a0| eat(__nikaia_a0), &make())`, so rustc read the closure parameter off eat's `&str` and bound T = str (NK1343 "size of str"); the same with `Vec[i64]` (`[i64]`) and with a second parameter. Cause traced to emit_core_args.nika emit_arg_value (the closures around a named function), not the text tiers. Fix: the checker records in a new fact `generic_fn_slots` (check_core_args_other) which parameters of the `fn(..)` slot are type variables; emit_arg_closure_params types those closure parameters as the function wrote them (`&String` where the slot lends), in all four closure paths; slots of a written type stay untyped, since their lent form is the view (`&[u8]` for `Bytes`, which a first draft broke in a_function_type_lends_a_struct_or_a_type_variable_parameter). No lowered std file changes its output.
Fixes: #2018
Tests: new generic_fn_value_lent_text (String, Vec[i64], two-parameter slot) failed on $NIKAIA_OLD (rustc "size of str / [i64]"), passes --both-settings; 10 neighbour tests of named fn values (#757 #516 #703 #732 #1504 #582) green --both-settings; probes struct, `ref String`, number, Bytes through gen all print; lower-std fixpoint (second build a no-op); cargo fmt, clippy -D warnings, pre-push green
Gate: green
Deviation: none
Found: `fn eat(a: String) -> i64 { return a.len() }` / `fn make() -> String { let mut s = String(); s.push_str("made"); return s }` / `fn main() throws { let v = [make(), make()]` / ` let n: Vec[i64] = v.iter().map(eat).collect()` / ` println(n.len()) }` via `nikaia run` on a binary of HEAD 3978da95 plus the fix for #2018: `check` accepts, `run` gives NK1343 "type mismatch in function arguments. Expected function signature `fn(&nikaia_std::block::Text) -> _` found function signature `fn(&str) -> _`"; it should print 2 (the lambda form `map(fn(a) { eat(a) })` prints 2); also fails with `let mut v: Vec[String] = []; v.push(make())`; suspected: emit_core_args.nika emit_arg_value hands a named function bare to a std method whose element is `Text` (no named_fn_values closure for std callees), check by lowering and reading the `.map(eat)` call
Needs: none
Changelog: Fixed: a named function whose `String` or `Vec` parameter is lent, handed to a generic `fn(T)` parameter (`gen(eat, make())`), no longer fails in rustc with "size of `str` cannot be known"
Issue: wrong I7: the cause is not the text tiers but the untyped closure emit_arg_value writes around the named function (emit_core_args.nika), from which rustc infers T
Owner: none
Comment: none
Friction: none
Disk freed: none (target/nikaia-project-tests 560M, / 18G free, no new cache entry over 100 MB)
Reviewed: a9be621d01cf88c8a7be4820770d39da825abeffa9472c0b00c67a43e8b1d6dd
Pushed: local 4a017c14795072dc680c85b64498b67a72dbe4e5
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
