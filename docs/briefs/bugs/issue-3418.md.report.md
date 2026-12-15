Result: done
Files: tests/compiler/tests/a_pub_list_field_shrunk_by_a_mut_parameter_keeps_a_dependency_types_rule.nika tests/compiler/tests/a_pub_list_field_shrunk_by_a_mut_parameter_keeps_a_dependency_types_rule.stdout
Commit: A pub list field shrunk by a mut parameter keeps a dependency type's length rule: test pinning the issue's shape (ADR-369 D2)
Body: The Found already passes on develop: fixed by "A pub field of a dependency's type handed to a mut parameter keeps the type's rule, and a mut parameter's unchanged field paths are prover names" (Fixes #2816), whose prover_rule_changed_lists_args asks each rule reading a field handed to a mut parameter (ledger mut flags), and whose type_rules.nika no longer counts a pub list read only by its length as open. That commit's test pins `fill`/`push`; the new test pins the issue's `shrink`/`pop`: `check` gives NK1300 "`lib::Ring's rule slots.len() == 4` is not proved: `shrink` takes `slots` as `mut` and may change it.", and under unproved-claims = "warn" the run stops with "a ring has four slots ... slots.len() is 3" (Part I 4.1, ADR-369 D2).
Fixes: #3418
Tests: nikaia test --both-settings --filter a_pub_list_field_shrunk (tests/compiler) ok; pre-push green; fails-before not run: every binary under target/bins postdates the fixing commit, and a pre-fix compiler build was not worth a cold cycle for a pin
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: broke I13: the Found was filed after the commit that fixes it had landed (its probe was run on an older binary)
Owner: none
Comment: none
Friction: none
Disk freed: none
Reviewed: 1503f7ab036dfb198d53d3411787f33ff641d956cf1b0981f980e437f1cefec6
Pushed: local 17a9f167771b9f766fa803f5d473c789723c899e
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
