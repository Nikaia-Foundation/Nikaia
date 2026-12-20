Result: done
Files: crates/nikaia-compiler/src/check_core_call_on.nika crates/nikaia-compiler/src/check_core_pilot.nika crates/nikaia-compiler/src/check_function.nika crates/nikaia-compiler/src/check_program.nika crates/nikaia-compiler/src/emit_function.nika crates/nikaia-compiler/src/emit_item.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_call_on.rs crates/nikaia-compiler/src/lowered/check_core_pilot.rs crates/nikaia-compiler/src/lowered/check_function.rs crates/nikaia-compiler/src/lowered/check_program.rs crates/nikaia-compiler/src/lowered/emit_function.rs crates/nikaia-compiler/src/lowered/emit_item.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/shape_walk_called_by_a_generic_method.nika tests/compiler/tests/shape_walk_called_by_a_generic_method.stdout
Commit: A method of a generic type handing its parameter to a shape walk is copied per type
Body: check_function_methods_through marks a method of a generic impl a shape walk (it reads T::kind itself, or hands a parameter or a self field of the impl's type to one), keyed Type::method with its slot under $slot; a call on a receiver records the copy for the slot's type (check_core_a_method_copy, an integer literal's slot for i64); emit_item writes each copy in its own impl Box<P>, keeping the method's name, so calls resolve by receiver type. Limits: a field's type is read only from a struct in the same file; the impl is not copied for types it is never called on.
Fixes: #3575
Tests: shape_walk (2, new shape_walk_called_by_a_generic_method failed on 98dcef0bb with NK1343 rustc "cannot find type T"), kind_ 31, generic 37, impl 27, reflect 7, all --both-settings green; probe prints "x y "; a method matching T::kind itself printed "?" before, now "x y "; clippy, cargo fmt, pre-push (expectations 948) green; lower-std fixpoint holds
Gate: green
Deviation: none
Changelog: Methods as shape walks: a method of a generic type that reads its parameter's kind or hands it to a shape walk is copied per type, as a generic function is (ADR-type-kinds-v1 D11).
Issue: meets I1-I13
Friction: target/fast/nikaia fmt (built at 98dcef0bb's parent tree) reindented every multi-line if-condition body in six files against HEAD's layout; dropped the churn with git diff -w and reapplied only the real hunks
Reviewed: a9d89e9188b5e82a8836893193b98a76fc6272c78bc6e3347fbe991e44789eb6
Pushed: local ca948fdf5b5865b7fd28d2e8fafb68d60eb73399
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDuAnAW4t6UTRVxPHB4
Disk freed: none needed; target/nikaia-project-tests 477M, / 47G free (32% used), no new cache entry over 100 MB
