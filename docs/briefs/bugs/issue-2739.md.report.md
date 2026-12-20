Result: done
Files: tests/compiler/tests/wide_of_inside_a_print_needs_no_parentheses.nika tests/compiler/tests/wide_of_inside_a_print_needs_no_parentheses.stdout tests/compiler/tests/wide_of_inside_a_print_needs_no_parentheses.stderr
Commit: Pin Wide::of inside a print building without rustc's unnecessary-parentheses warning
Body: The Found's probe `fn main() throws { let v: i64 = -5; println(Wide::of(v).sign()) }` prints only -1 on HEAD 086e94bf7 (lowered `let __wide: i128 = (v) as i128;`, no outer pair): fixed by "Wide's makers come out without the parentheses rustc warns about" (954ca2134, Fixes #2668), which made emit_wide_call in emit_core_wide.nika write the makers bare, so the suspected cause was right and already fixed. The new test pins the issue's shape (a maker inside a print's argument, with sign, product and from_halves) with an empty .stderr.
Fixes: #2739
Tests: nikaia test --both-settings --project tests/compiler --filter wide_of_inside_a_print with $NIKAIA_OLD (086e94bf7): ok; no fails-before run, since every binary in target/bins postdates 954ca2134 and a build of the unfixed tree only for it is a cold cycle
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Friction: none
Disk freed: none (target/nikaia-project-tests 1.8G, / 14G free)
Reviewed: ce9af83743e9d21693d2d40ec7b097c18c3c57dbbf1b41c692e2d7f6f43e5b5f
Pushed: local 12ea0c76a606fd834c2c391ef9d8fd17a09217ac
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
