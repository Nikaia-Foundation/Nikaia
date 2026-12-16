Result: done
Gate: green
Tests: the issue's probe (with its `ref` parameters, as filed) prints `true` on the binary of 39fded943 with no change, so it was fixed before this run (the fixing commit not traced); tests/compiler/tests/a_match_bound_optional_is_lent_to_a_ref_optional.nika (already on develop from 6ef3679f6, as a known defect moved by `nikaia test --known`) widened: its "Known defect" header replaced by what it pins, and the binding handed on in the arm (`match i { I::F { r } => g(r), }`) and a null optional added, .stdout `true true false false`, --both-settings ok; --filter match 97 ok, option 111 ok, ref 418 ok; test --std --filter grammar_ 21 ok; no compiler change, so no lower-std, cargo fmt or clippy run needed for it; pre-push adr-refs red only for tests/compiler/tests/a_field_of_a_for_element_is_handed_back_as_a_view.nika:3 (ADR-views-v4, from e2fab5606, not this change)
Deviation: no fix: the probe already runs; the commit only pins it, as the order says for a probe that runs
Found: none
Needs: none
Changelog: none (the defect was fixed earlier; this commit adds test cases only)
Issue: fits I1-I13; I7 not checked: the probe no longer fails, so `emit_arg_opening`'s `lent_args` could not be traced
Friction: none
Body: Test only. The test pins a match-bound optional of a borrowed enum handed to an `R?` parameter (bound by a `let` and handed on, or handed on in the arm, present and null), lowered as the `Option<&R>` it lends.
Files: tests/compiler/tests/a_match_bound_optional_is_lent_to_a_ref_optional.nika tests/compiler/tests/a_match_bound_optional_is_lent_to_a_ref_optional.stdout
Commit: A match-bound optional handed to an optional parameter is pinned by a test
Fixes: #2863
Reviewed: 532af37e6e824b279068b41100260a4d9ccfb4d0889d6b8d2ecb05b4a816d6d5
Pushed: local a67df585fbb40c8ffc47a349ee1f07f8a8658b8c
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR9ZyDyjzGL7zNznCUz
