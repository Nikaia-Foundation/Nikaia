Result: done
Files: crates/nikaia-compiler/src/emit_core_args.nika crates/nikaia-compiler/src/sharing.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/emit_core_args.rs crates/nikaia-compiler/src/lowered/sharing.rs tests/compiler/tests/known/a_copy_called_with_its_type_in_brackets_takes_its_arguments_as_any_call.nika tests/compiler/tests/known/a_copy_called_with_its_type_in_brackets_takes_its_arguments_as_any_call.stdout tests/compiler/tests/a_copy_called_with_its_type_in_brackets_takes_its_arguments_as_any_call.nika tests/compiler/tests/a_copy_called_with_its_type_in_brackets_takes_its_arguments_as_any_call.stdout tests/compiler/tests/a_shared_handle_given_to_a_call_with_its_type_in_brackets_keeps_one_count.nika tests/compiler/tests/a_shared_handle_given_to_a_call_with_its_type_in_brackets_keeps_one_count.stdout tests/compiler/tests/a_copy_called_with_its_type_in_brackets_takes_its_arguments_as_any_call.stderr tests/compiler/tests/a_shared_handle_given_to_a_call_with_its_type_in_brackets_keeps_one_count.stderr
Commit: A call with its types in brackets hands its arguments over as the call without them does
Body: The issue's own probe (a lent value) already passed: 51c9bb4ab9 (the commit of #4657) gave emit_call_filled the `&`. Its other argument shapes still drew NK1343 where the call without brackets works: a `mut` parameter (no `&mut`), `i64?` given a plain value (no `Some`), a lambda, a shared handle. emit_call_filled (emit_core_args.nika) now writes its arguments through emit_core_args as the plain call does; its own shorter rule a_copy_lends is gone. A second cause, also for a generic that walks no fields: sharing.nika's call_path knew no name for `f[T](s)`, so the handle was counted atomic (Arc) and the parameter plain (Rc); filled_callee names it now, and code called out of a list stays unseen. Both are needed for the one known defect, hence one commit. No Rust added by hand.
Fixes: #5303
Pushed: local 05afb1fa8901396c8c4cfbe1aea413e492716ecf
Tests: both new tests fail on the unfixed compiler (NK1343) and pass now, their calls without brackets gave the same output before; 460 tests of tests/compiler by filter (generics, kinds, reflection, grammar, sharing) green at both settings; fixpoint, clippy, unproved, pre-push (expectations 1250) green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A call that names its types in brackets, `f[T](x)`, hands over a changed, optional or shared argument as `f(x)` does; it was an internal compiler error (#5303).
Issue: wrong I7: the lent `&` it names was already written on develop since 51c9bb4ab9; the reduced argument writing of emit_call_filled was the right place, but failed for `mut`, optional, lambda and shared arguments
Friction: none
Disk freed: none; test cache 8.4G, 12G free on /
Reviewed: 525ad10bda0dc7543964ac3891131c5783f2e8b4c27f25a3387b4e2c7ec97cc9
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx1WsxcgRCme3g4Utf
