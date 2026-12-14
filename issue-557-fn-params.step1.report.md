Result: done
Files: crates/nikaia-compiler/src/check_core_ops.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_ops.rs tests/compiler/tests/boxed_field_of_a_lent_parameter_taken_by_coalesce.nika tests/compiler/tests/boxed_field_of_a_lent_parameter_taken_by_coalesce.stdout
Commit: A boxed field of a lent or mut parameter taken by ?? is read through the box, not moved out
Body: `t.code ?? return f(t)` with `t` a parameter the function lends (or a `mut` one) and `code` a boxed field of a recursive type was marked a move (`boxed_moves`, #2406) since the binding's type is no view; the emitted `nikaia_std::boxed::open(t.code)` moved out of `&Type` and rustc refused it (NK1343). `check_core_ops_a_boxed_move` now skips a parameter the function does not keep (its contract's `keeps`) and a `mut` one. Found while moving the function-head rules of #557.
Changelog: A boxed field of a lent or `mut` parameter taken by `??` (`t.code ?? return …`) is read through the caller's value instead of moved out of it, which drew an internal compiler error (NK1343).
Part: #557
Tests: boxed_field_of_a_lent_parameter_taken_by_coalesce (new; failed before the fix with NK1343 "cannot move out of `t.code` which is behind a shared reference" and "... a mutable reference"), --filter boxed --both-settings 19 ok, --filter coalesce 42 ok
Gate: green
Reviewed: fbb139dc3dc313b2080484928bb5049b62c9ccf7d810ffedff91d6f54d2f6980
Pushed: local bbda8876b465407b8975298c131bf0416f627cb1
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR9ZyDyjzGL7zNznCUz
