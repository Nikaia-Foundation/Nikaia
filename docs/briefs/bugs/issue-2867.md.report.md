Result: done
Files: see the step reports issue-2867.md.step1.report.md and issue-2867.md.step2.report.md
Commit: A value whose cleanup may pause, made in an argument a `sync` function's method lends, is NK2202; A `ref` parameter of a type whose cleanup may pause is lowered `&Cleaned<T>`, not `Cleaned<&T>`
Body: The issue's probe was already NK2202 on develop edf6fa280: d90e57647 (Fixes #2589, "A value whose cleanup may pause, made in an argument a `sync` function's callee lends, is NK2202") fixed it, and its test a_pausing_cleanup_of_a_value_lent_to_a_call_in_a_sync_function_is_nk2202 pins that shape. The method form still panicked: `t.eat(Res { name: "a" })` with `fn eat(self, r: Res) sync throws {}`. Traced to check_core_args_lent, which answers false for any method that takes a receiver. Fixed by check_core_args_lent_past_a_receiver in check_core_args.nika, now NK2202 (ADR-297 D3). A second commit fixes a lowering defect in the same area: a `ref Res` parameter of a type with a pausing cleanup was lowered `Cleaned<&Res>` and rustc refused it (NK1343). It is now `&Cleaned<Res>`, in emit_core_ty_named in emit_core_types.nika (ADR-297 D1).
Fixes: #2867
Pushed: local ac89bb321, local 80dcaaaa8
Tests: a_pausing_cleanup_of_a_value_lent_to_a_method_in_a_sync_function_is_nk2202 (new) failed on $NIKAIA_OLD (only `viewed` refused) and passes now; a_view_of_a_value_with_a_pausing_cleanup_is_a_view_of_its_wrapper (new) failed on $NIKAIA_OLD (rustc NK1343 `&Res: Cleanup`) and passes now; `nikaia test --both-settings --filter cleanup` 16 passed; lower-std fixpoint stable after each change; clippy -p nikaia-std --features compiler clean; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A value whose cleanup may pause, made in an argument that a `sync` function's method only lends (`t.eat(Res {..})`), is now NK2202 instead of a run-time panic (ADR-297 D3). A `ref` parameter of such a type (`fn look(r: ref Res)`) now builds instead of failing with NK1343 (ADR-297 D1).
Issue: complete
Friction: scripts/probe.nika always runs target/fast/nikaia, so a fails-before probe through it with $NIKAIA_OLD silently uses the new binary; only `$NIKAIA_OLD test --filter NAME` showed the before result
Disk freed: target/i2867 removed; target/nikaia-project-tests 2.1G, / 12G free, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
