Result: done
Files: scripts/drive.nika
Commit: drive_issue_check passes only operands as open issue numbers: three NK1308 above the census
Body: develop's compiler now follows outside data through the list drive_issue_check hands to process::command; process::is_operand proves each number is no option.
Pushed: local d7010f0b26d1454de72b5296fbafe5f043b16ec0
Tests: drive_issue_check and drive_queue* (7 passed); warnings on scripts/drive.nika green; pre-push green
Gate: green
Deviation: the red is develop's alone (origin/develop 825dea4b18 gives 16 for a census of 13 with a compiler built from the merged tree), fixed forward in the lane as these are ordinary short checks
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Friction: develop holds three NK1308 above the census since a compiler change left scripts/ uncounted (a compiler .nika counts only its own package)
Disk freed: none
Reviewed: f41475d1694acf70ba351af026c6bf1a1304a6d265f563f967d5b5efc4af14bd
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx3YvXsuJ1jVZUtGFE
