Result: done
Files: packages/yaml/src/main.nika packages/yaml/tests/quoted_scalars.nika packages/yaml/tests/quoted_scalars.stdout packages/yaml/tests/bounds.stdout packages/yaml/nikaia.contracts packages/yaml/nikaia.derived packages/yaml/nikaia.lock benches/yaml/README.md
Commit: yaml: read a quoted scalar's runs with one search for their stop bytes
Body: Measured first (callgrind, events.off): per-byte rules were Double (26.1 M of scalars' 209.9 M, its DoublePlain*/DoubleWord+ per character), Single (9.8 M, SingleChar per character) and Plain (434.6 M of large); Comment already lowers `until("\n" | eof)` to memchr's scan_to_line_ending and Blanks/Eol are under 1 %. The form that reaches rt::find is winnow-grammar's character loop `(not(a) not(b) not(c) any)+` in a lexical (upper-case) rule, at most three one-byte stops (expr.rs char_loop_scan -> FindBytes2/3), besides `until`. Double's fast path, its DoublePart run and SingleChar's run are now that loop; a DoublePart run a line break ends drops its trailing spaces and tabs in `line_part` (AtBreak), so the folding is as before. Plain cannot: it stops at space, tab, \r, \n and ':' (flow adds ,[]{}), five or more bytes, and a search to ':' '#' '\n' would swallow the blanks before a comment or line end, which no grammar form gives back; indentation is a run of spaces, which a byte search cannot end. Both reasons are in the README.
Fixes: #2418
Tests: events.off callgrind, checks off: scalars 209.9 M -> 125.0 M, large 4,395.2 M -> 4,350.9 M, deep 121.5 M -> 121.4 M; outputs of small, large, deep, scalars byte-identical (cmp) between the HEAD build and the change; packages/yaml `nikaia test --both-settings` (scratch copy) 36/36 after re-recording bounds.stdout (line numbers only, +10); quoted_scalars gains a tab-in-line and blanks-after-escape case (pins behaviour, passes before and after); bench.nika rerun, README table updated; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: yaml reads a quoted scalar's runs as one vectorised search for its quote, backslash or line break: scalars 210.8 -> 125.0 M instructions (0.80 of saphyr-parser), large events 1.48 -> 1.43
Issue: wrong I7: the issue lists comments and indentation as per-byte runs, but Comment already lowers to memchr's scan_to_line_ending and Blanks/Eol cost under 1 % of large; broke I5: the plain-scalar stop set `:`, `#`, line break is not the scalar's end (trailing blanks before a comment or line break are not the scalar's), so that item cannot be built as written
Friction: none
Disk freed: 1.9G of scratch copies (my package, bench repo, events project); target/nikaia-project-tests 3.7G, / 9.4G free; no new cache entries over 100 MB
Reviewed: 2063f3ec92d8575e84b5875c4c714da9fc04c34efa9876d35ba2cb35f434b77e
Pushed: local 8ca37266ba3d8789c5e1f7af6b5b68f11fd09679
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwSpspVvrTQMgwWNUS
