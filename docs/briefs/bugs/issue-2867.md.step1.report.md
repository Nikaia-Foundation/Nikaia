Result: done
Files: crates/nikaia-std/src/compiler/check_core_args.nika crates/nikaia-std/src/compiler/lowered/check_core_args.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/a_pausing_cleanup_of_a_value_lent_to_a_method_in_a_sync_function_is_nk2202.nika tests/compiler/tests/a_pausing_cleanup_of_a_value_lent_to_a_method_in_a_sync_function_is_nk2202.stderr
Commit: A value whose cleanup may pause, made in an argument a `sync` function's method lends, is NK2202
Body: The issue's probe (`eat(Res { name: "a" })` from a `sync` function) is already NK2202 on develop edf6fa280, fixed under #2589 by d90e57647 ("A value whose cleanup may pause, made in an argument a `sync` function's callee lends, is NK2202"), whose test a_pausing_cleanup_of_a_value_lent_to_a_call_in_a_sync_function_is_nk2202 pins that shape. Its method form still panicked "a call the compiler proved cannot pause paused": `let t = Table { n: 1 }; t.eat(Res { name: "a" })` with `fn eat(self, r: Res) sync throws {}`, lowered `t.eat(&Cleaned::new(Res {..}))`. Traced: check_core_args_other (check_core_args.nika) marks the argument discarded only when `lends`, and check_core_args_lent answers false for every method that takes a receiver. Fix: the new check_core_args_lent_past_a_receiver asks lends_in_own / lends_in at the position past `self`, as the emitter writes the call, and the argument goes into state.discarded. Now: "error[NK2202]: `eaten` is `sync`, but the cleanup of `Res`, `Res::cleanup`, can pause." (ADR-297 D3). A non-sync caller of `t.eat(Res {..})` still runs.
Fixes: #2867
Changelog: A value whose cleanup may pause, made in an argument that a `sync` function's method only lends (`t.eat(Res {..})`), is now NK2202 at compile time instead of a run-time panic (ADR-297 D3).
Reviewed: bf427d3a86b5580c16d3d0cc4ce39c93b80efe9477a281ff1cb3193da5f10d45
Pushed: local ac89bb321ddfa3e969f65080ab240bb5cfb1d1c1
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
