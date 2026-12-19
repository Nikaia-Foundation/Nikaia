Result: done
Files: crates/nikaia-compiler/src/check_fallible.nika crates/nikaia-compiler/src/check_core_places.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_fallible.rs crates/nikaia-compiler/src/lowered/check_core_places.rs crates/nikaia-std/src/regex.rs crates/nikaia-std/src/text_pos.rs crates/nikaia-std/std.contracts tests/compiler/tests/regex_find_from_a_position.nika tests/compiler/tests/regex_find_from_a_position.stdout tests/compiler/tests/regex_captures_from_a_position.nika tests/compiler/tests/regex_captures_from_a_position.stdout tests/compiler/tests/regex_a_search_from_a_position_of_another_text_is_refused.nika tests/compiler/tests/regex_a_search_from_a_position_of_another_text_is_refused.stderr
Commit: std::regex: find and captures search from a position, `from:` a text::Pos of the searched text
Body: `re.find(s; from: p)` and `re.captures(s; from: p)` take a `text::Pos` of `s`, defaulting to its start (ADR-text-positions-v3 D2); the search is `Input::span(from..len)`, so `\b` and `^` still see the text before `from` (test `\b\d` from inside `12` finds `3`). A position past the end or inside a scalar stops the program as `s.after(from)` would (panics = true, as `str::find`). The checker follows a group's positions to the searched text (`captures` keeps `s`, `group`/`named` keep the captures' text, check_core_places.nika `check_pos_text_of`), and a `from:` of another text is NK1214 as at `str::find` (`check_pos_call`). A method option `from: text::Pos = s.start()` left out lowers to the new hidden `nikaia_std::text::Pos::START` (check_fallible.nika `method_options`); Rust added: that const and the `searched` helper in regex.rs (the existing D8 wrapper), for #557 / #125.
Fixes: #673
Tests: new regex_find_from_a_position, regex_captures_from_a_position, regex_a_search_from_a_position_of_another_text_is_refused, all NK1109 (no option `from`) on $NIKAIA_OLD; `nikaia test --both-settings --filter regex` 13/13; filters position 38/38, method_option 5/5, text_search 1/1; it contracts:: 58/58; clippy nikaia-std clean; pre-push green (expectations 931)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: std::regex searches from a position: `re.find(s; from: p)` and `re.captures(s; from: p)` start at a `text::Pos` of `s` (its start by default), seeing the text before it for `\b` and `^`; a group's positions are known as the searched text's, and a position of another text is NK1214.
Issue: complete
Comment: none
Friction: `nikaia fmt` of check_core_places.nika rewrites about 50 untouched lines (bodies of multi-line `if` conditions de-indented), so the file is not in fmt's style at HEAD; I committed only my hunk in the file's existing style.
Disk freed: none (target/nikaia-project-tests 11M, / 51G free, no new cache entry over 100 MB)
Reviewed: ad980aa7eca888feabd178b8243ab2acf1a36de15749e144a4eade58335e72a3
Pushed: local 169e9c1ebb7b0e99b35c3fe9a24d060181af6b62
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhh5STUvMhR6eYrPtmJ
