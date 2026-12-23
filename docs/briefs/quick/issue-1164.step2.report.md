Result: done
Files: crates/nikaia-compiler/src/check_arms.nika crates/nikaia-compiler/src/check_core_args.nika crates/nikaia-compiler/src/check_core_flow.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_arms.rs crates/nikaia-compiler/src/lowered/check_core_args.rs crates/nikaia-compiler/src/lowered/check_core_flow.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_list_of_tuples_with_a_null_part_holds_that_part_as_nullable.nika tests/compiler/tests/a_list_of_tuples_with_a_null_part_holds_that_part_as_nullable.stdout tests/compiler/tests/a_number_beside_text_and_a_null_in_a_list_is_refused.nika tests/compiler/tests/a_number_beside_text_and_a_null_in_a_list_is_refused.stderr
Commit: A list of tuples with a null part holds that part as a T?
Body: `[("a", 0), ("b", null)]` stopped at rustc's E0308: only a bare `null` element made a list one of `T?`, a `null` inside a tuple did not. `tuples_meet_at_null` (check_arms.nika) now joins the tuples part by part with the rule bare elements have, at any depth, and marks the plain parts `Some`; an `if` or `match` whose ends are such tuples joins the same way. In the same join: whole numbers beside a `null` are an open integer's `T?` (`for n in [0, null] { show(n) }` was NK1343 too), and a number beside text or a float no longer passes because a `null` is there (NK1154 instead of NK1343).
Part: #1164
Tests: a_list_of_tuples_with_a_null_part_holds_that_part_as_nullable fails on $NIKAIA_OLD with NK1343 and NK1154; 909 of 910 programs (null, tuple, list, arm, match, _if_, option, number, catch) green, a_function_that_starts_its_value_passes_an_option_sink is red on $NIKAIA_OLD too
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A list, `if` or `match` of tuples with a `null` part holds a `T?` there, as `[0, null]` does: `[("a", 0), ("b", null)]` no longer needs its type written.
Issue: complete
Friction: none
Reviewed: b6dda6ceb33c374479d1a2093138db9316016850f2ee7c4bb05740b528a00405
Pushed: local 9aa8ca997a3643b30f14fd1e7e6ca302c0721b80
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx7GuZeyoBgsidSUJk
