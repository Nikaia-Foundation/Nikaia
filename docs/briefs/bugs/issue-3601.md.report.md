Result: done
Files: none
Commit: none
Body: The issue's probe already passes on develop (96571ad8e): `target/fast/nikaia run` of it prints NK2106 with "help: Hand over a copy: `allow.packages?.clone()`". Fixed by "NK2106's help copies an optional part as `p.b?.clone()`" (b401f9a13, Fixes #2598: check_values.nika `a_part_of_a_loan_handed_over` now writes through `a_copy_said`). The same probe was filed again as #3608 and is already pinned by "NK2106's copy help on an optional map field through a `let` over a place: two tests" (505110003): tests/compiler/tests/an_optional_map_field_of_a_let_over_a_place_is_copied_with_a_question_mark.nika (the exact probe, .stderr with `?.clone()`) and following_the_copy_help_on_an_optional_map_field_compiles.nika. No new test needed, nothing committed.
Pushed: none
Tests: nikaia test --filter for both pinning tests in tests/compiler: 2 passed
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: #3601 Already fixed by b401f9a13 (Fixes #2598) and pinned by 505110003 (Fixes #3608, the same probe); duplicate of #3608, close.
Friction: none
Disk freed: none (test cache 550M, 46G free)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
Supervisor: 2026-12-19: accepted (already fixed by b401f9a13 and pinned by 505110003; duplicate of #3608, closed)
