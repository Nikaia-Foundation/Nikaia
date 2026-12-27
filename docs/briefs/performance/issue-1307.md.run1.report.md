Result: blocked
Files: none
Commit: none
Body: Stopped at the dependency check, before any edit or further reading. #1307 waits for #1909 (driver comment, 2026-11-16). #1909 is not in the prompt's issue states, and `git log -400 --grep='Fixes #1909'` finds no fix, so it counts as open. There are `Part of #1909` commits (8fefbcae `sysroot_named_key`, d7eb59fc, 758a2772, bcfd86ab). They key each file on the names it reaches, transitively. That is the mention-based key that #1307's Decided section turned down in favour of read-tracking.
Pushed: none
Tests: none, nothing built
Gate: green
Deviation: none
Found: none
Needs: #1308 (the rest of the 15 s goal, front work on a cache hit; #1909 is closed, its Option C built)
Supervisor: 2026-11-19: #1909 is closed (Option C, the named key, built; the owner's decision of 2026-11-17 keeps read-tracking (B) only for the case that C measures too coarse, which it does not for signature changes). #1307 is closed as superseded; the rest of its 15 s goal is front work on a cache hit (about 100 s: parse, ledger, graphs), carried by the incremental ledger (#1308)
Changelog: none
Issue: broke I2: #1307's Decided (read-tracking in the host, 2026-11-07) disagrees with the name-based key that #1909 step C built (`sysroot_named_key`, sysroot_cache.nika, commit 8fefbcae); once #1909 closes, the issue must say whether read-tracking is still wanted or whether the 15 s goal is measured against the named key
Owner: none
Comment: #1909 #1307 waits on this issue; part C built a name-based key (`sysroot_named_key`). Please close it with `Fixes #1909`, or name the steps left, so #1307 can be re-scoped (read-tracking vs the named key) and queued.
Friction: none
Disk freed: none
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Needs: #1308
