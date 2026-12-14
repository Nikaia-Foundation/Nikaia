Result: blocked
Files: none
Commit: none
Body: The probe still fails on develop b10f0726 (`fn main() throws { let mut s = String() s.push_str("ab\ncd") let m = s.find("\n") ?? return println(s.before(m.start)) println(s.after(m.end)) }` gives NK1171 `String` has no method called `before` / `after`), and this is no defect: ADR-374 as a whole is not built yet. `String::find` still returns `i64?` (`let s = "ab\ncd"; let m = s.find("\n") ?? return; println(m.start)` gives NK1245), `text::Match` in std.contracts says "without its positions until that is built", and there is no `text::Pos` type. D3/D4 need D1 (the `Pos` type), D2 (`find` returns a `Match` with `start`/`end`) and D5 (source tracking, NK1214), and ADR-374 section 5 says every text cut in the repo gets rewritten (38 in tools). That work is #743, which docs/bootstrap.md and project_status_and_roadmap.md name as the issue that builds `text::Pos`, and no `Fixes #743` commit exists.
Pushed: none
Tests: probe run on target/fast/nikaia (built 1 commit before HEAD, grammar.rs only; std.contracts has no `String::before`/`after`/`between`/`split_at`/`start`/`end`, so a fresh build would refuse it the same way)
Gate: green
Deviation: none
Found: none
Needs: none (the cuts it waited for are built: s.before/after/between at a text::Pos)
Changelog: none
Issue: wrong I7: the cause "not built, std text methods" is not a missing std method. ADR-374 D1/D2/D5 (`text::Pos`, a `find` that returns a `Match`, source tracking) are not built either, so this issue repeats part of #743 and should wait on it, or be closed as its duplicate
Owner: none
Comment: #743 The yaml lane wants ADR-374 D3/D4 cuts (`before`/`after`/`between` at `Match` positions) so packages/yaml can stop cutting `bs[a..<b].text()` and paying from_utf8 (about 5 % of benches/yaml large, per #2410). #2410 waits on this issue
Friction: none
Disk freed: none (target/nikaia-project-tests 3.6G; / 15G free of 252G; no cache entries created)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwSpspVvrTQMgwWNUS
Needs: none (the cuts it waited for are built: s.before/after/between at a text::Pos)
