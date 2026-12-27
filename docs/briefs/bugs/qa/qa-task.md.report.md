Result: done
Files: none
Commit: none
Body: The red test range_spelling::no_nika_source_in_the_tree_was_left_on_the_old_meaning checked c68ccb7c, which predates 3e836cd8cd ("The range of a test says that its end is included"); that commit on HEAD already fixes it.
Fixes: none
Pushed: none
Tests: cargo test --profile fast -p nikaia --test it -- range_spelling:: on HEAD 79f5203b, 6 passed
Gate: green
Deviation: no commit was needed
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: qa-input.txt held a check of c68ccb7c although 3e836cd8cd on HEAD already fixed its only red step; the checkout also holds uncommitted changes to crates/nikaia-compiler/src/*.nika and a moved known/ test that are not QA's and were left untouched
Disk freed: none (target/nikaia-project-tests 11G, 11G free)
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtRknhwqsENZBbw9yX
