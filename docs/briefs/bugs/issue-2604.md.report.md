Result: done
Files: scripts/drive.nika tests/compiler/tests/drive_proved.nika tests/compiler/tests/drive_proved.stdout
Commit: The driver's proof measurement judges proved.nika's run on stdout and names stderr's last line when it fails
Body: Step 1's code (no `2>&1`) had landed untested in "The driver reads proved.nika's figures from stdout alone"; this commit moves the judgement into drive_proved_summed (dir, version, sha, process::Output): summary from stdout only, else one `PROVED <sha8> not measured: scripts/proved.nika failed: <stderr's last line>` (stdout's last line when stderr is empty). New `--proved-summed DIR VERSION SHA SCRIPT` runs `sh ./SCRIPT` as a stand-in for proved.nika so the test reaches real split output.
Fixes: #2604
Tests: drive_proved (+3 rows: warnings on stderr incl. a `proved: ` line give the same row as the plain case; exit 1 names stderr's last line; empty stderr names stdout's) passes on $NIKAIA_OLD; fails-before not meaningful: HEAD's drive.nika already reads stdout alone and lacks --proved-summed; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: wrong I7: the `2>&1` the issue traces was already removed on develop by "The driver reads proved.nika's figures from stdout alone"; only the test, the stdout fallback and the failure row were left
Owner: none
Comment: none
Friction: none
Disk freed: none (target/nikaia-project-tests 556M, disk 11G free)
Reviewed: 4fd97b6b185bddcaeeae2ee58d1b28daa39abb6d8bf3c151467a4109af64ca23
Pushed: local 4c4a18532384b1368095ac1fb692c4995dedffac
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
