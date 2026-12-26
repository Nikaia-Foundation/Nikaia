Result: done
Files: crates/nikaia-std/src/compiler/text_tiers.nika crates/nikaia-std/src/compiler/lowered/text_tiers.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/tuple_let_view_of_temporary_into_string.nika tests/compiler/tests/tuple_let_view_of_temporary_into_string.stderr
Commit: Mark tuple-let parts of a view of a temporary unkept, so the checker refuses them with NK1105 instead of the internal error NK1343
Body: Before this change, the text-tier pass (tier_let) marked a single name bound to a view of a temporary as unkept (#2182) but not the parts of a tuple let. So in `let (_, after) = line.split_once("=") ?? continue` inside a loop over `read(path).lines()`, `after` stayed a kept view, the declared `String` `trigger` became the tier `&str`, and rustc refused `return trigger` (NK1343). The tuple-let parts now take the same unkept test (unkept_root or views_a_temporary), so the position stays owned and the checker refuses `trigger = after` with NK1105.
Fixes: #2679
Tests: the new test tuple_let_view_of_temporary_into_string fails on the unfixed compiler (target/bins/cd19002f6c4c: NK1343) and passes now; nikaia test --both-settings --project tests/compiler, filtered on tuple, split_once, temporary, unkept and view: 375 passed, 0 failed; the issue's line.trim() and pair.1 shapes still give NK1105, and the parameter-rooted and named-source tuple lets are still accepted; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Fixed: a tuple let of a view of a temporary (`let (_, after) = line.split_once("=") ?? continue` in a loop over `read(path).lines()`) assigned to a `String` is now refused with NK1105 (write `.clone()`) instead of the internal error NK1343
Issue: wrong I7: the cause was in text_tiers.nika tier_let (tuple-let parts were never marked unkept), not in check_binds.nika tuple_let/a_tuple_part_is_lent; the checker was already right once the tier stayed owned
Friction: scripts/probe.nika --file refuses a probe in the scratchpad (a path outside the working directory), so the probes were run with target/fast/nikaia check and run directly
Disk freed: none; target/nikaia-project-tests is 556M, 11G free on /, no new cache entry over 100 MB
Reviewed: a89d6cf2f5afa7236d03633cc3ab2c25a44ff7727cd8fda76de6d1266ae452a6
Pushed: local ed74cc24471f12a57b8df3c92e772ea18aab8015
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
