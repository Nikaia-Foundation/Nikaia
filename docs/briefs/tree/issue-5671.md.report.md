Result: done
Files: scripts/drive.nika docs/supervisor.md tests/compiler/tests/drive_merge_unproved.nika tests/compiler/tests/drive_merge_unproved.stdout
Commit: drive: a merge that conflicts in a ledger of unproved checks is counted again
Body: Where both sides of the lane driver's merge of develop changed a package's nikaia.unproved, the merge starts from the lower of both totals of each kind (and of each file, so the files named are those that grew above both sides), runs scripts/unproved.nika -- --refresh --package DIR in the tree worktree with the compiler built there, stages the ledger and logs `MERGE re-counted DIR: <counts>`. A grown count, or a side without the ledger, aborts and escalates. The retries with our side of the lowered files or with their emitter keep the settled ledger, and the one-side fast path is not taken. The integrator's --queue-merge still skips a lane whose ledger conflicts, as it does for a .bounds conflict.
Fixes: #5671
Pushed: local 43f8f11351e1a85945f92cddd50336ee3bed9601
Tests: drive_merge_unproved (new: both lowered; with a lowered file conflicting too and regenerated from our side; one lowered and one added a check; one deleted the ledger) passes, and against HEAD's scripts/drive.nika it failed (escalated on each conflict); all 59 tests of `--filter drive` passed, and after a last edit of comments only the 4 of `--filter drive_merge`; pre-push green. The test's cargo is a stub and its package small: a merge of the real compiler package was not run.
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: The lane driver settles a merge conflict in a package's `nikaia.unproved` itself: it counts the merged tree against the lower of both sides' totals, commits the ledger, and stops only where a count is above them
Issue: broke I11: it did not say whether the integrator's `--queue-merge`, whose merges make their own resolution (drive_queue_merge_try), is meant; taken as the lane driver's merge only, as the title and the named functions say
Friction: `nikaia check scripts/drive.nika` prints many NK1350/NK1308 warnings first, so a new error is missed unless the output is filtered for `^error`
Disk freed: none; target/nikaia-project-tests 4.0G, 9.5G free on /, no new cache entry over 100 MB
Reviewed: 11e974b7177441bf006f954a8f4776e0eacb74a7fc7f0ee5c1a7555df1e21952
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwjcuwyqY9HL6hq1Uj
