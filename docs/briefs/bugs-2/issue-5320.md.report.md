Result: done
Files: scripts/drive.nika tests/compiler/tests/drive_backup.nika tests/compiler/tests/drive_backup.stdout tests/compiler/tests/drive_check_turn.nika tests/compiler/tests/drive_check_turn.stdout
Commit: A restarted driver no longer takes back lane files it had handled
Body: The resume restores missing lane files only when the backup is not this checkout's own last one (its tree against target/drive-backup.<lane>.last, written after each backup push). In the same checkout a missing file was handled and removed; a container that was taken back still gets all of them, an unhandled check result included, which leaving out check-result.txt by name would lose. A backup before the exit would leave a kill in between open, and would drop check-again.txt from the backup while its check still runs. The rule holds for every lane file: check-again.txt, check-rounds.txt, unpushed.txt, a brief's .running. The marker is now one per lane, since two lanes may share a checkout; the first start after this change still restores once. On a new container a result handled after the last backup is handled once more, then stays gone.
Fixes: #5320
Tests: drive_backup and drive_check_turn fail with HEAD's scripts/drive.nika (the escalation repeats, a handled green result comes back: the suspected case is real) and pass with the fix; nikaia test --filter drive_ 52 passed; pre-push green; no Rust or compiler source changed, so no build, clippy or lower-std
Gate: green
Deviation: To build item 1 names two ways (leave the two files out, or back up before the exit); built a third, the resume recognises this checkout's own last backup, because it alone keeps an unhandled result of a lost container and also covers item 2's files
Found: none
Needs: none
Changelog: The driver's resume no longer brings back lane files that were handled and removed since this checkout's last backup
Issue: complete
Owner: none
Friction: nikaia fmt rewrites scripts/drive.nika and the two test programs whole (over 2000 lines), so only the own hunks were kept by hand
Disk freed: 0 MB; target/nikaia-project-tests 3.8G, 14G free; no new cache entry over 100 MB
Reviewed: 77563f3845e9a8a8182b7cf93e93cb14bb3254002d778b3c10f410b90eb2d2ad
Pushed: local d53989e17871ca9f6523a469599d697970e8a14f
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDu2vdXFhv7n2QcGAcj
Supervisor: 2026-12-25: auto-accepted (Result/Deviation as written)
