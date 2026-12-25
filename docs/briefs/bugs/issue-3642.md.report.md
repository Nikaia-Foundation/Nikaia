Result: done
Files: tests/compiler/tests/a_span_times_a_u32_twice_is_a_span.nika tests/compiler/tests/a_span_times_a_u32_twice_is_a_span.stdout
Commit: A span times a u32 chained twice stays a span: pin it with a test
Body: The probe already passes on develop: fixed by "An instant minus an instant is a duration: a library operator's result comes from its ledger entry" (Fixes #3640; arith_library_result in check_arith.nika now types a listed library operator from its ledger entry, so `a * n` is a time::Duration, no longer Unknown). The test pins `a * n * n` and `n * a * n` (both 4000000000); on a0359e936's binary it gave NK1210 "`u32` has no method called `in_nanos`" and NK1103 "This value is `u32`".
Fixes: #3642
Tests: new test a_span_times_a_u32_twice_is_a_span ok with --both-settings on HEAD's binary ($NIKAIA_OLD 52d34a28e); fails on a0359e936's binary (NK1210, NK1103)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none (cache 754M, disk 43G free)
Reviewed: 86e7e3c5fde43b9a616beb4aa9bfcabf72b1f711774310fc57c2c9539455bcb5
Pushed: local 0ca2f2a07b03e219a4f3b6a66df48cd323b38e00
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
