Result: blocked
Files: none
Commit: none
Body: the cuts s.start(), s.end(), before, after, between landed in "A text position is a text::Pos: s.start(), s.end(), a regex match's start/end, and the cuts before/after/between (ADR-374 D1-D3)" (Part of #743), but the issue's probe and the yaml cuts still need parts of ADR-374 that #743 has not built yet: D2 (find gives a text::Match), D4 (p.forward(bytes:)) and D7 (a grammar over text hands out a text::Pos). Nothing built, nothing committed.
Pushed: none
Tests: probe run with target/fast/nikaia built from HEAD cfb13983: `fn main() throws { let mut s = String() s.push_str("ab\ncd") let m = s.find("\n") ?? return println(s.before(m.start)) println(s.after(m.end)) }` gives NK1245 "can't tell what type `m.start` is" (and the same for `m.end`), because s.find still returns i64? (ADR-374 D2 not built); `let p = s.start().forward(bytes: 2) ?? return` gives NK1171-style "`.forward()` is in no declaration" for text::Pos (D4 not built)
Gate: green
Deviation: none
Found: none
Needs: none (D7 is built: a grammar over text hands out a text::Pos and a text::Match)
Changelog: none
Issue: wrong I7: the cause "not built, std text methods" is only half right: before/after/between/start/end are built now (Part of #743), and what is still missing is ADR-374 D2 (find returning a Match), D4 (forward) and D7 (grammar Pos), all items of #743; the unblock comment's "positions come from the grammar" assumes D7, which is not built, and yaml's fold scans bytes of a String with no grammar position at all
Owner: none
Comment: #743 #2410 waits on D2 (text find giving a text::Match), D4 (Pos.forward(bytes:)) and D7 (a grammar over text hands out text::Pos): its probe `let m = s.find("\n") ?? return; s.before(m.start)` is NK1245 today, and `s.start().forward(bytes: 2)` says `.forward()` is in no declaration
Friction: none
Disk freed: none (target/nikaia-project-tests 377M, disk 7.6G free of 252G; no cache entry created)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwSpspVvrTQMgwWNUS
Needs: none (D7 is built: a grammar over text hands out a text::Pos and a text::Match)
