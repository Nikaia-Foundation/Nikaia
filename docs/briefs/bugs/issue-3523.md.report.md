Result: done
Files: crates/nikaia-compiler/src/check_core_args.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_args.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_mut_lambda_parameter_for_a_plain_fn_param_is_nk1102.nika tests/compiler/tests/a_mut_lambda_parameter_for_a_plain_fn_param_is_nk1102.stderr
Commit: a lambda that says `mut b` handed to a program's own `fn(Box)` is NK1102, as the reverse is, instead of reaching rustc
Body: Probe (issue's snippet) on HEAD 6bdfb8563 gave NK1343 "cannot borrow `*b` as mutable, as it is behind a `&` reference"; now NK1102 "This lambda takes `mut b`, but `fn(Box) -> i64` lends parameter 1 without `mut`." (supervisor decision 2026-12-13 on #3523). Cause traced: check_core_args_lambda_says_mut (check_core_args.nika) checked only a missing `mut`; it now also refuses a `mut` the type does not lend, for the program's own functions and code (declared_here or no callee); std signatures stay out, since Locked::update hands its block the value in place and net::Listener::serve its handler an owned connection, both written `fn(T)`. The kept form (lambda stored in a struct field via a `fn(Box)` parameter) reached rustc the same way and is refused too.
Fixes: #3523
Tests: new a_mut_lambda_parameter_for_a_plain_fn_param_is_nk1102 failed on $NIKAIA_OLD (rustc failed, not a refusal), passes now; fn_type_mut_param* (3), a_lambda_parameter_takes_its_written_type, a_call_of_mut_code_drops_the_rule_of_self, par_iter_gate_options, net_listener_serve_answers*, locks_update_all_is_the_way_out, entry (37) green except a_rejected_loop_guess_leaves_no_entry, red on $NIKAIA_OLD too; nikaia check of every tests/compiler test with `fn(mut` draws the new refusal only in the new test; pre-push expectations: a_moving_field_taken_out_of_a_parameter_still_keeps_it and let_moved_read_again red, both red on $NIKAIA_OLD too (not this change)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A lambda that declares `mut b` handed to a `fn(S)` parameter of the program's own is refused with NK1102 naming both types, as `fn(b)` to a `fn(mut S)` already was, instead of an internal rustc error.
Issue: complete
Friction: none
Reviewed: 10103911749a60a70b639519a8974b395affe67455c5ec32ec75ade7f3cd7c17
Pushed: local f091f729a05f0c94e2d4367d4b69ce6496236207
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
Disk freed: none (cache 2.3G, / 29G free; removed scratch target/i3523)
