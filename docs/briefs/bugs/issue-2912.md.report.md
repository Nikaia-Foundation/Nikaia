Result: done
Files: tests/compiler/tests/a_dot_after_a_safe_bytes_of_a_text_option_is_nk1125.nika tests/compiler/tests/a_dot_after_a_safe_bytes_of_a_text_option_is_nk1125.stderr
Commit: A `.` after `?.bytes` of a text option is NK1125, not NK1245: pinned
Body: Already fixed on develop by "`?.bytes` of a `String?` lends it and is typed `Bytes?`, positional or option" (023c40061, Fixes #2911; check_fields a_safe_field types `s?.bytes` of text as `Bytes?`). Probe `fn maybe(x: i64, label: ref String?) -> i64 { let n = label?.bytes.len() ?? 0; return n + x }` now gives NK1125 "A `Bytes?` may be missing" (plus NK1261 for the `ref`), which Part I 2.3 *A `?.` guards its own member and no more* prescribes for `a?.b.c`; the issue's expected `2`/`own1` was wrong for that shape. `label?.bytes?.len() ?? 0` runs and prints 4 / 2 with `ref String?` and `String?`, as `safe_text_view_of_an_option_lends` already pins. The new test pins the refusal of the issue's literal shape.
Fixes: #2912
Pushed: local 0d6ca13d765445e33966aedfa392bc5520b0054f
Tests: new test passes on target/fast (HEAD 1304e49ab) with --both-settings; fails on target/bins/4ea77b78f1b4 (before 023c40061) with NK1245
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: wrong I5: the expected result `2`/`own1` for `label?.bytes.len()` contradicts Part I 2.3 (a `.` after a `?.` member is NK1125); only `label?.bytes?.len()` has a type
Owner: none
Comment: none
Friction: none
Disk freed: none (cache 2.1G, disk 9.1G free, no new entry over 100 MB)
Reviewed: 12d3375083b0728bd4be79ef3320086b9a38d88a667cd15996544cd7d7d9232a
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
