Result: partial
Files: tests/compiler/tests/drive_queue_waits.nika
Commit: drive_queue_waits keeps the filed-Founds case on an unrenamed report: a handled report holds only through its Needs
Body: a373031b0 made drive_report_waits ignore the issues filed from the Founds of a renamed run<k> report; #20 and #21 of the test used run1 reports, so #20 no longer waited for #909. They now use issue-N.md.report.md, which still exercises the filed-Founds path.
Part: #2694
Tests: drive_queue_waits ok (--both-settings)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Friction: none
Reviewed: 5ed15529dbc29d1c77c9dbf5901bf191da384c43537322dcbecad0c8001e718e
Pushed: local eb3233d57fc6891ad71203a92d8b78d9af63a883
Attribution:
Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
