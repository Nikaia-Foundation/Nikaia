Result: done
Files: crates/nikaia-std/src/compiler/text_tiers.nika crates/nikaia-std/src/compiler/lowered/text_tiers.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/a_part_of_a_returned_tuple_of_both_kinds_of_text_is_handed_back.nika tests/compiler/tests/a_part_of_a_returned_tuple_of_both_kinds_of_text_is_handed_back.stdout
Commit: A part of a returned tuple of both kinds of text, handed back as String, makes the result mixed
Body: Probe `fn first_or_failed() -> String { let pair = failing() catch { return "failed" } return pair.0 }` over `fn failing() -> (String, String) throws { return (load("a"), load("c")) }` gave NK1343 (EitherText into Text at `return pair.0`) on HEAD 9255ef3ae; now prints `failed` (Part I 7.1). The neighbour `fn direct() -> String throws { return plain().0 }` failed the same way; `let pair = plain()` then `return pair.1` already worked. Cause traced to text_tiers.nika: `source_of` did not see through a `catch` (so the local had no declared tuple and `pair.0` read as owned), and `part_root` asked only `place_of`, so a part read off a call had no position. Now `source_of` sees through a `catch` whose handler leaves (new `a_jumping_block`: return, break, continue, throw), as through a `?`, and `part_root` asks `source_of`. The new test failed on the unfixed binary ($NIKAIA_OLD: three NK1343, lines 29, 34, 38).
Fixes: #3380
Pushed: local 9d18db28ae1e54fd03ef6e8b6a1ee1b5c100ee8f
Tests: new a_part_of_a_returned_tuple_of_both_kinds_of_text_is_handed_back green under --both-settings (NK1343 x3 on $NIKAIA_OLD); --filter both_kinds 8/8; --filter tuple, text_, mixed: 20 "settings disagree" in the batch run, every one green when re-run alone (load on the shared machine); lower-std fixpoint unchanged (second build a no-op); pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A part of a returned tuple of both kinds of text handed back as `String`, through a `catch` that leaves or read off the call, builds (#3380)
Issue: complete
Friction: a batch `nikaia test --both-settings --filter tuple` run showed 20 "settings disagree" failures that all passed when run one by one, which cost a re-run
Disk freed: none (target/nikaia-project-tests 1.9G, / 5.5G free, no new cache entry over 100 MB)
Reviewed: 0393722dd34d2ee1690a114a2d1303e2914abe42341b0df356afe6449fedc514
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
