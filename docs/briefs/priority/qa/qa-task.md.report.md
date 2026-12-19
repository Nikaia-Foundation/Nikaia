Result: done
Files: tests/compiler/tests/a_kept_text_parameter_is_proved_once.nika
Commit: Write the views for len() on text in a_kept_text_parameter_is_proved_once (NK1383)
Body: the sweep of NK1383 missed this test's embedded program (sha.len() on a String) and its own exe.len(); now sha.bytes.len() and is_empty().
Pushed: local de9df70b4e1270071f141d6ca022f0e644d7288a
Tests: nikaia test --filter a_kept_text_parameter: 2 passed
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
Reviewed: 8db28836f652b3f942d3de21498c3b104f8305edfd6ff1759c671542ffdcee6b
Attribution:
Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhf7BpkQqdgexnBTF1S
