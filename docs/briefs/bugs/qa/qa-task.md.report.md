Result: done
Files: tests/compiler/tests/a_map_of_made_keys_is_trusted_beside_cli_args.nika
Commit: Test a_map_of_made_keys_is_trusted_beside_cli_args: write .bytes.len() and is_empty() (NK1383)
Body: the test's source and its toolchain() used text len(), which draws warning NK1383 and broke the expected stdout; same count with .bytes.len() / is_empty().
Pushed: local ebdbab54c4d34feff18a91b917eb19f067bee090
Tests: nikaia test --filter a_map_of_made_keys green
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
Reviewed: 4910d5ced57a68c17b9ccf7caa80eade4a29948c35c1b5aa90a8c24c5f0f8938
Attribution:
Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
