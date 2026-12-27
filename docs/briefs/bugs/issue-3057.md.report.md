Result: done
Files: tests/compiler/tests/a_loop_step_reads_a_right_shift_of_a_negative_number_rounded_down.nika tests/compiler/tests/a_loop_step_reads_a_right_shift_of_a_negative_number_rounded_down.stdout
Commit: A loop's step that reads a right shift of a negative number is read rounded down
Body: The issue's probe and the decision's general case (a shift of a possibly negative value in a loop's step, read as the floored quotient `2^k·q <= a <= 2^k·q + 2^k - 1`) already pass on develop: built by "A mask or a shift inside a value is a bounded number of its own" (d16974b8d, #3105): prover_loops.nika `loop_bits` names each `x >> k` (k in 1..=62) fresh with prove_terms.nika `shift_facts`, the same reading as the bounds walk; this commit only pins it. The test's `floored` (d in -2..=-1, `pos = pos + 1 + (d >> 1)`, `assert(pos <= 0)`) proves only under the floored reading: its twin with `(d / 2)` gives NK1300 "`assert(pos <= 0)` is not proved ... no invariant found for the loop that changes `n`" on HEAD's build, as it must (truncation gives 0 for d == -1).
Fixes: #3057
Tests: new test a_loop_step_reads_a_right_shift_of_a_negative_number_rounded_down green with --both-settings on $NIKAIA_OLD (c7b8cec8b); fails-before not run: no binary older than d16974b8d is kept in target/bins and the fix is not mine to revert; the `/ 2` twin's NK1300 shows the test tells the two readings apart; perfgate not run (no compiler change)
Gate: green
Deviation: the To build's prover change was not built: it landed under #3105 (d16974b8d) before this run; only the tests were added
Found: none
Needs: none
Changelog: none
Issue: wrong I7: the cause no longer holds on develop: lin_term_in reads a shift through `bits_result_name` and loop_bits gives it shift_facts since d16974b8d (#3105); the decision comment's To build was already built
Owner: none
Comment: none
Friction: scripts/probe.nika refuses a --file outside the working directory, so probes ran with target/fast/nikaia run from the scratchpad
Disk freed: none (target/nikaia-project-tests 647M, 5.6G free)
Reviewed: 944d58baea69e4e94a7909f2baa75421338efa8b385f066472f894a403520ad0
Pushed: local 385c601f93dd99fdee0c64a02d2f565176562681
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-12-06: auto-accepted (Result/Deviation as written)
