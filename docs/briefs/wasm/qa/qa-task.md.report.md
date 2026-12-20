Result: done
Files: tests/compiler/tests/wasm_entry_point_that_touches_a_file.nika
Commit: tests: the wasm entry-point test asks is_empty(), not len() on text (NK1383)
Body: exe.len() on a String is refused since ADR-320; the test failed on that before it ran.
Pushed: local 14aedafc4726593878dfbbf3194b743872410810
Tests: wasm_entry_point_that_touches_a_file ok
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none
Reviewed: f8bb2218224748bb8a01b19367c04cfc802f01335f2b896b9021f55e4d5d0303
Attribution:
Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDuaBq79iLDvmojLDGR
