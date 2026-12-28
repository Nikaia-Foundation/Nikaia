Result: done
Files: crates/nikaia-compiler/src/check_arm_leaves.nika crates/nikaia-compiler/src/lowered/check_arm_leaves.rs crates/nikaia-compiler/src/lowered.rs tests/compiler/tests/match_arms_each_hand_over_the_same_name.nika tests/compiler/tests/match_arms_each_hand_over_the_same_name.stdout tests/compiler/tests/match_arm_hand_over_then_read_after_is_refused.nika tests/compiler/tests/match_arm_hand_over_then_read_after_is_refused.stderr
Commit: check: a match whose arms each hand over the same name takes it once on every path
Body: `let made = match n { null => node, i => counted(node, i) }` was refused with NK2105 although only one arm runs: `hands_over_read_at` recorded the first arm's taking with the choices of the statement around the `match`, so the second arm's read was held to come after it. The taking now carries the choices its read stood in (ADR-collections-v4 D41). A read after the `match` is still refused.
Part: #4032
Tests: match_arms_each_hand_over_the_same_name (refused with NK2105 on the compiler before the fix), match_arm_hand_over_then_read_after_is_refused
Gate: green
Changelog: Fixed: a `match` whose arms each hand over the same name (`let x = match n { null => a, i => f(a, i) }`) is no longer refused with NK2105.
Reviewed: 29738a85fc6cedc2149224dffd5151fcf365fe0d81f9344616345f1ed7e322ca
Pushed: local eb42312bbca7d8ecec0462cdab15a3a5f52d4c66
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtgiwyAuS2FF64javP
