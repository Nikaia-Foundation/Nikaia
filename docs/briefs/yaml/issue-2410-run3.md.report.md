Result: done
Files: tests/compiler/tests/a_text_cuts_at_the_ends_of_a_found_match.nika tests/compiler/tests/a_text_cuts_at_the_ends_of_a_found_match.stdout
Commit: A test pins the text cuts at a found match's ends: before, after, between, start(), end() (ADR-374 D1-D3)
Body: the Found's probe already prints `ab` and `cd` on develop (target/fast/nikaia built at HEAD a5e78cb0); built under #743 by "A text position is a text::Pos: s.start(), s.end(), a regex match's start/end, and the cuts before/after/between (ADR-374 D1-D3)" and "A text search gives a text::Match: find(needle; from: Pos) and rfind, split_at(Pos), and the find sites migrated (ADR-374 D2, D3)"; the new program pins the probe with between, start() and end() (I13). No compiler change.
Fixes: #2410
Tests: nikaia test --both-settings --project tests/compiler --filter a_text_cuts_at_the_ends_of_a_found_match ok; pre-push green; fails-before not applicable (the fix landed before this run)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: wrong I7: the cause "not built, std text methods" was ADR-374 D1-D3 as a whole (Pos, a find giving a Match), built under #743, not a few missing methods; broke I13: the yaml fold/block cuts (D8) are named as motivation but are not a To build item or in Done when
Comment: #743 packages/yaml's fold and block cuts (main.nika `bs[skip..<size].text()` and so on) step through bytes and need D4 `Pos.forward(bytes:)` to cut at text positions: `s.start().forward(bytes: 1)` gives NK1171 today (`.forward()` is in no declaration)
Friction: none
Disk freed: none (cache 2.3G, disk 13G free)
Reviewed: 4719d08622808e5ebe27b026c0f4b4b60bb7b31d236f79d23d3703e8bd855a8a
Pushed: local 4a9bec3168b155d133a09c00c41f568a8eb4fe12
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwSpspVvrTQMgwWNUS
