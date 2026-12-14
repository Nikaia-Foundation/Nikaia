Result: blocked
Files: none
Commit: none
Body: Item 1 is already on develop ("grammar lowering: a lexical rule's guarded run (x:any if(c))+ is one byte scan between its first and last character as written", Part of #3193, with test a_guarded_character_run_is_one_scan and the README figures); the issue's last comment moves what is left of Done when (Plain on large 706.0 M inclusive, 598.8 M without resolve, against saphyr's 426 M; deep +0.13 %) to #3243, which closes this issue, so this run built nothing.
Fixes: none
Pushed: none
Tests: none run; nothing changed
Gate: green
Deviation: none
Found: none
Needs: #3243
Changelog: none
Issue: broke I13: the issue stays queued as ready though its comment hands the rest of Done when to #3243 and says #3243 closes it; it should carry the blocked label until then
Owner: none
Comment: #3193 Rerun found item 1 on develop and the rest of Done when handed to #3243; nothing built, waits for #3243.
Friction: the driver queued an issue whose own last comment says another open issue (#3243) finishes and closes it
Disk freed: none
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwSpspVvrTQMgwWNUS
Needs: #3243
