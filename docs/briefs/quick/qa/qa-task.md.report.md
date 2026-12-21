Result: done
Files: none
Commit: none
Body: nothing to fix. The short check's red was perfgate's check.gate +4.63 % (1077319983 vs 1029607107). At HEAD 5d8498a57 the same command (perfgate --only brc.nikaia,check.gate,check.chain) gives check.gate 1029687024 (+0.01), check.chain 547639071 (-8.07), brc.nikaia +0.04: Perf: green. Callgrind of `check --bounds scripts/gate.nika` on the driver's fast binaries of c12a7d6, a199757 and 5d8498a is 814.92M, 814.92M, 814.98M, so no unpushed commit moves check.gate. The red run's check.chain (+0.00) against today's -8.07 shows it ran a compiler older than HEAD (a stale or half-lowered build).
Fixes: none
Pushed: none
Tests: perfgate rows above, green at HEAD
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Friction: the red gave one row and no way to tell which binary it counted; perfgate prints no commit
Disk freed: none
Attribution:
Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx7GuZeyoBgsidSUJk
