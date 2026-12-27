Result: done
Files: scripts/drive.nika tests/compiler/tests/drive_blocked_on.nika tests/compiler/tests/drive_blocked_on.stdout
Commit: drive: a Needs: decision line holds on none of the issues it cites
Body: drive_blocked_on skips a `Needs:` line whose value starts with `supervisor decision` or `owner decision` (the owner's is the same case: a decision holds through the supervisor, and #2646's report had one citing #1634); a `Needs: #A, #B` or `Needs: #A to be fixed` line still holds, and a blocked report's `Found:` lines still do. New hook `drive.nika -- --blocked-on [--handled]` reads a report on stdin and prints what it holds on, or `none`. drive_report_aside writes the held list drive_report_waits builds from drive_blocked_on, so a decision line's numbers no longer reach its `Needs: #M`.
Fixes: #2656
Tests: new tests/compiler/tests/drive_blocked_on (probe of the issue gives none; listed and to-be-fixed Needs still hold) green, and red with the fix's line put back (hook kept); drive_improve_plan, drive_issue_check, drive_queue_waits, drive_wake, drive_wip, found_collected: all green; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: drive: a report's `Needs: supervisor decision` (or owner decision) line no longer holds its issue on the issues it cites as context; a new `--blocked-on` hook shows what a report holds on.
Issue: complete
Friction: `nikaia fmt scripts/drive.nika` rewrote the whole script (744 lines), since scripts/ are not in fmt's style; the file had to be restored and the edit put back.
Disk freed: none; test cache 1.3G, 12G free on /, 0 new entries over 100 MB
Reviewed: 1c4029652ff5a5eebf5fa506792797353e8c648d78b161554df94abc1363f5c0
Pushed: local dc0d523fb7d5d5968353c8f61bce922077282724
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
