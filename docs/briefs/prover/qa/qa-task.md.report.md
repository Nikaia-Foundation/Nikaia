Result: done
Files: tests/compiler/tests/a_found_rule_over_pub_fields_library.nika
Commit: tests: a_found_rule_over_pub_fields_library reads the report on stdout, not the NK1316 warning the default now prints on stderr
Body: unproved-checks defaults to warn, so check --bounds prints NK1316 on stderr; the test merged stderr and matched its lines. Expectation unchanged.
Pushed: local f3ade55bcbd62db088b1ab38f758dfb8a3403550
Tests: a_found_rule_over_pub_fields_library ok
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
Reviewed: eb2f8af032f36adc36f448a49bc2a8b6524b27f15407c4d37b63edb9af0e94e5
Attribution:
Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfkyvaANYaLDjyWFkZ
