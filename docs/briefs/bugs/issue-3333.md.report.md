Result: done
Files: tests/compiler/tests/a_shared_number_literal_handed_to_a_lent_i64.nika tests/compiler/tests/a_shared_number_literal_handed_to_a_lent_i64.stdout
Commit: test: a Shared of a number literal handed to a lent i64 is copied out
Body: The issue's probe (`let c = Shared(7)`; `peek(c)` with `fn peek(c: i64) -> bool`) already passes on develop be3c6a509 (prints `true`, exit 0); it was fixed by commit "check: a Shared of a word that copies, handed to a parameter of the word, is copied out of it" (the fix for #3334): `check_arguments.nika` records a hull whose deref is a copying word fitting the parameter in `copied_args` and the emitter writes `*c` (Part I 6.2). That commit's test pins the open literal only into a `u8` parameter, so this commit pins the issue's exact `i64` shape.
Fixes: #3333
Tests: new a_shared_number_literal_handed_to_a_lent_i64 green with `nikaia test --both-settings --project tests/compiler`; on the pre-fix binary target/bins/5c898f8c0b4d it fails with NK1343 `Expected type i64` (rustc), as the issue reported
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: wrong I7: the suspected cause was right in substance but the typed variant `let n: i64 = 7; let c = Shared(n); peek(c)` draws no NK1102 on develop (it is copied out, prints `true`), so the settling check the issue names no longer settles anything
Friction: none
Disk freed: none (target/nikaia-project-tests 1.9G, / 6.6G free, no new cache entry over 100 MB)
Reviewed: 2ab0f6c9a832a671a4623820765a533b0f334ac29be3e4cf0b7be42ea18b797b
Pushed: local 4d2c3803ab6d6928d55c7b7d10d3d173364571ce
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
