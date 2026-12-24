Result: done
Files: tests/compiler/tests/views_a_text_a_method_keeps_lives_as_long_as_the_list.nika tests/compiler/tests/views_a_text_a_method_keeps_lives_as_long_as_the_list.stdout
Commit: tests: a text made after a list and kept there by a method lives as long as the list (ADR-views-v5 D32)
Body: The probe of #3797 already passes on `develop`: 258375e0d6 (#3798) added `stored_method_arguments` in buffers.nika, which reads a method's `stores` as `call_origins` does for a function. `w.word(text, out)` with `text` made after `out` prints `ho`, as ADR-views-v5 D32 says; on 7d3be2548b, before that commit, it was NK1343 "`text` does not live long enough". This test pins the named-text shape through a type's own method, a trait's, a bound, a method that hands both on, and the free function. No compiler change.
Fixes: #3797
Tests: new test green with --both-settings on HEAD's binary (a59a23557a). On the pre-fix binary 7d3be2548b the issue's exact probe gives NK1343, and the new test is refused with NK1106 at its trait impl, before the inherent-method part is reached. Also run by hand on HEAD and passing: an argument made in the call, a loop, a temporary receiver, a field receiver. pre-push green.
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Friction: none
Disk freed: 0; target/nikaia-project-tests 7.1G, / 18G free; no new cache entry over 100 MB
Reviewed: ac8322d86c4c7d6bf10cc1696d3d14620b6c433d7e78f0080ce51dd9b2cac0e9
Pushed: local fe261520d36a3f8ce45b61088edb6418150638a3
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtRknhwqsENZBbw9yX
