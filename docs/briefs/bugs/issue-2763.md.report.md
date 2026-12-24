Result: done
Files: tests/compiler/tests/std_option_kept_literal_text.nika tests/compiler/tests/std_option_kept_literal_text.stdout
Commit: A `let t: String = "…"` put into process::Input::Text or process::Stream::File in a call's option is accepted: a test pins it
Body: The Found's probe passes on develop: `use std::process` / `fn main() throws { let t: String = "x"; let o = process::run("cat", []; stdin: process::Input::Text(t)); println(o.stdout) }` prints `x`, exit 0; the Stream::File(p) twin with `let p: String = "/dev/null"` prints `0`; the unannotated forms still draw NK1106 with help `declare let t: String = "x"`, which now compiles as promised (ADR-282 D12). Fixed by "A name bound to a literal and put into a variant or struct written out in a call's option is text of its own" (Fixes #2655; cause traced there: text_tiers.nika tier_expr never walked a call's option values, new option_values). Its test option_kept_literal_text pins only user types; the new test pins both std shapes the Found names. Duplicate of #2655.
Fixes: #2763
Pushed: local 4876d4b21768fe7bba0b9002e553b6bcd48eaddf
Tests: target/fast/nikaia test --both-settings --project tests/compiler --filter std_option_kept_literal_text ok; pre-push green; fails-before not run: no binary from before f1b39002f in target/bins and a pre-fix build would need a second target/ (the fix already closed #2655 with its own failing-before test)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none (cache 1.3G, 13G free, no new entry over 100 MB)
Reviewed: 75d58bd83dfd7d3e13f93bcfa240fc1eb407302213e965cd01a513162dd717f5
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
