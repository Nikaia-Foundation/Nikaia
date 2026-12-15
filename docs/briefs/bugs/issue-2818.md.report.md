Result: done
Files: tests/compiler/tests/a_parameter_built_into_a_list_a_keeper_takes_is_moved.nika tests/compiler/tests/a_parameter_built_into_a_list_a_keeper_takes_is_moved.stderr
Commit: test: a String parameter built into a let-bound list process::run keeps is moved, NK2105 (pins the fix of #2631)
Body: The Found's probe already gives NK2105 on develop (26f7dc9c4): fixed by "A name built into a let-bound list a std keeper takes is moved into it, so a later read is NK2105 (ADR-views-v4 D5)" (Fixes #2631, 2026-11-29, after the 0.0.1556 binary #2811's run used), in text_tiers.nika's late walk (late_literal_parts / late_kept_literals), not check_core_stmt.nika's mixed bindings. That commit's test pins a local; the new test pins the issue's shape, a String parameter. `["hi", work.clone()]` builds and prints `hi w` / `w`.
Fixes: #2818
Pushed: local cbbde47af09a1137e25c7c3f8f4fca719f3f4c5f
Tests: new test passes with nikaia test --both-settings --filter a_parameter_built_into_a_list; fails-before not run: no binary in target/bins predates the fix and a cold build of its parent was not worth it (I13 pin)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: wrong I7: the cause lay in text_tiers.nika's late walk (fixed under #2631), not in check_core_stmt.nika's mixed_leaves/either_bindings
Owner: none
Comment: none
Friction: `nikaia test --bless --filter NEW` did not create the missing .stderr of a new test; wrote it by hand from the output
Disk freed: none (project-tests cache 2.0G, disk 12G free)
Reviewed: a63d772deca5cdb5a7622dc41f31332a07d79f97f0d5ab90dddf37c378c85065
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
