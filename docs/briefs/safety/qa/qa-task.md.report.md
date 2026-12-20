Result: done
Files: tests/compiler/tests/process_command_tool.nika
Commit: tests: process_command_tool asks exe.is_empty() instead of exe.len() (NK1383)
Body: the test's toolchain() used len() on text, refused by NK1383; the program now checks, the output is unchanged.
Pushed: local e068418982497bce7de2c19c0afde129e70b629c
Tests: nikaia test --filter process_command_tool ok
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
Reviewed: 820c170e679484f36b6ac86aa7b85aaf041a1dbb8aab796ac290bf9bb041db07
Attribution:
Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
