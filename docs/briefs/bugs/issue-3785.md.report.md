Result: done
Files: tests/compiler/tests/a_named_variant_s_field_from_a_parameter_is_a_view_of_it.nika tests/compiler/tests/a_named_variant_s_field_from_a_parameter_is_a_view_of_it.stdout
Commit: A test pins that a named variant's field built from a parameter is a view of it
Body: The Found's probe (`fn one(n: String) -> Tok { return Tok::Named { w: n } }`, then `println(x)` after `one(x)`) prints `a!` twice on develop, as ADR-views-v5 D16 says, instead of NK2105. "Text in a named variant field of a stream item takes its tier" (3c587122b6, the fix for #4525) made a named variant's field a text position in `declared_of` (text_tiers.nika), the cause the Found traced. No compiler change here; the test also covers the shorthand field, a second field beside it, a lent struct's field, an if's branches and a walked element.
Fixes: #3785
Tests: the new test green with --both-settings on HEAD's binary (9779afaa0e). Fails-before not run: the fix is already on develop and no binary from before 3c587122b6 is kept; that it is the fixing commit is read from its diff, not from a run of its parent.
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Friction: none
Reviewed: 1c003b0c14ad663caea427a482bb1c9501c6964c0eabf06b0bc9b1044e14244d
Pushed: local 73cf097075af076dfa6fcc7fab1b405988618976
Disk freed: none; target/nikaia-project-tests 2.1G, / 19G free, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtRknhwqsENZBbw9yX
