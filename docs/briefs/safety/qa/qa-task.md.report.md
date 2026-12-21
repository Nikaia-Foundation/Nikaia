Result: done
Files: crates/nikaia-std/src/runtime/process_command.nika tests/compiler/tests/drive_cleanup.nika
Commit: nikaia fix: process_command.nika's redundant ref (NK1261) and drive_cleanup's last-use .clone() (NK1350) deleted
Body: the two files above the warnings census (docs/warnings.baseline) after the process::command moves; edits made by nikaia fix.
Pushed: local 86984e6aef97255fc2a95bd0f413d57467499abe
Tests: warnings.nika green; nikaia test --filter drive_cleanup ok; lower-std unchanged
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Friction: none
Reviewed: 7755aee36f39b0afcfa51327a61dd3c9b88ee497a843a8219de031553404ee2d
Attribution:
Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
