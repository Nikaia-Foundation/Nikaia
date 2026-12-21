Result: done
Files: scripts/pre-push.nika
Commit: pre-push expectations_tests hands fs::Root::Dir a clone of the copy path (NK2105 broke pre-push)
Body: 45c263b8d made expectations_tests keep `copy` in fs::Root::Dir(copy), so pre-push.nika drew NK2105 at its callers and every pre_push_* test printed exit 1. Fix: Dir(copy.clone()).
Pushed: local e9de619e2857fb664c54dd3f873c16cce08d6e3d
Tests: pre_push_staged_only, pre_push_walk_version, pre_push_generated pass; pre-push.nika runs green; tests/compiler nikaia build leaves ledgers unchanged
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
Reviewed: 81a632e9d91c7970fe1bac691feb3fcbd47c21aa64299295295a15c4190ba6a8
Attribution:
Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
