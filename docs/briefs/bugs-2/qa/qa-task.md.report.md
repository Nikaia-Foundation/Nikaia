Result: done
Files: tests/compiler/tests/comptime_grammar_in_any_function.nika
Commit: tests: the new comptime grammar program loops with `..<`
Body: b30369d074's program wrote `for i in 0..2`, which the range_spelling guard refuses; `0..<3` runs the same values, so its expected output is unchanged.
Pushed: local 40da72ea91b7f666929d2b994bae15579e7f1052
Tests: comptime_grammar_in_any_function (both settings) green; it range_spelling:: 6 passed; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Friction: none
Disk freed: 0 (13G free, target/nikaia-project-tests 3.6G)
Reviewed: f3455ae900c5cb048ea8f7bdd2f39e223aa69574785fa5c73e4565dcca6d617c
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDu2vdXFhv7n2QcGAcj
