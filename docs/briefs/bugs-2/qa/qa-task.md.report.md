Result: done
Files: tests/compiler/tests/a_throw_through_a_module_alias_raises_the_module_s_error.nika
Commit: tests: the alias-throw program writes its range as 1..<3, so range_spelling passes
Body: The range_spelling guard refuses a `for` head with a bare `..`; the program from 7ba5976312 wrote `1..2` (1 and 2). `1..<3` runs the same turns.
Pushed: local 83b6e8a6a3d2ca7ad7083e0065a615d0fd506734
Tests: cargo test --test it range_spelling:: 6 passed; nikaia test --filter a_throw_through_a_module_alias --both-settings ok
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Friction: none
Disk freed: none (cache 3.0G, 23G free, no new entry over 100 MB)
Reviewed: 38bcd431dff7e3e1e0ce6124c0b50de433d3bf4460985f809b940fe65a954b3a
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDu2vdXFhv7n2QcGAcj
