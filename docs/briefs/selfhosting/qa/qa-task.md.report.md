Result: done
Files: crates/nikaia-compiler/src/parse_numbers.nika tests/compiler/tests/a_let_of_a_choice_between_places_lends_them.nika tests/compiler/tests/view_field_takes_owned_nullable.nika
Commit: Drop the four NK1261 and NK1350 warnings that went over the census
Body: parse_numbers.nika drops a last-use clone of widest; two tests drop a redundant ref on text (the nullable test's shown() clones its result, its fields are plain String?).
Pushed: local e2d319ed579eb967946bd4cb6cf842aac80dc1e6
Tests: warnings green; the two touched tests ok (both settings for the second)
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
Reviewed: 36274bf5e4aa4e5f4e7b583b75a292cb17378312bc54e97c15f21d4bd17ef012
Attribution:
Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgjRw4muv7VDzhwED8
