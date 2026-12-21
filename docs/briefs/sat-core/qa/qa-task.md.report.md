Result: done
Files: packages/logic/tests/a_bv_bit_atom_is_decided_by_the_sat_core.stdout packages/logic/tests/a_bv_equality_of_constants_is_answered.stdout packages/logic/tests/a_bv_sat_model_is_checked_by_words.stdout packages/logic/tests/a_bv_script_over_the_bound_is_unknown.stdout
Commit: logic: the four a_bv_ tests record their output without the strategy table, which holds only under a step budget
Body: The pinned lane's short check is the whole package's tests with the pin; four a_bv_* tests failed on 5b8bd2e61 already, before the SAT-core commits. bv's cc7a1924e recorded them under the strategy table (`1/walk`); develop's fe0289935 (the table holds only under a step budget; the tests run at steps=0) moved their output to the pre-table one (`3`, `0/pre:l2f0`). Re-recorded with `nikaia test --filter a_bv_ --bless`; the diff only drops `/walk` and changes counts.
Pushed: local 9d54041ae678fc648116f7fc927b118ab1673464
Tests: packages/logic a_bv_ 4 passed (fast build, and 4 red before on the pin and on a copy of 5b8bd2e61); whole package with the pin: 123 passed, only these 4 failed; sat_core_watches_one_list_per_literal and xor_parity_chains ok, both settings.
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Friction: a package `nikaia test` rewrites packages/logic/nikaia.lock (toolchain, source hash), left uncommitted; two whole-package runs at once give "Text file busy".
Disk freed: none
Reviewed: 920fcc8bd56bd1e9df16a201c40aea4a95ee1fbf44f580e1ac39a557408a19c1
Attribution:
Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhdt1HoerzhApEEjujc
