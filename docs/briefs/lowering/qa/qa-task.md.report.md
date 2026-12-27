Result: done
Files: tests/compiler/tests/a_list_of_views_handed_on_on_one_path_ends_on_the_others.nika
Commit: The list-of-views test writes its range with the end excluded
Body: range_spelling was red on `for n in 0..1 {`; `0..<2` runs the same two turns. The `unproved` red needed no change: its compiler-package check was killed by the memory cgroup's OOM killer (empty stderr), and alone it passes with every ledger current.
Pushed: local ac25cc0a3aeb6a7c167a17f08bef79e5afd0bbba
Tests: range_spelling 6/6; the edited test program; scripts/unproved.nika --check exit 0 (compiler index 870, overflow 909, division 3, current; peak 2.98 GB in one nikaia process)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: the merge check runs `unproved` (one nikaia process of 3 to 3.3 GB) beside clippy, logic-sound and the perf gate under a 14.3 GB cgroup; dmesg shows it OOM-killed during this check, and unproved.nika then prints only `nikaia check failed:` with nothing about a signal
Disk freed: none (test cache 2.3G, 5.7G free on /)
Reviewed: d2a9cbfa1e8802db13b07e61fcb12e0d72db74956d88bb495305ae6983c2e344
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDuAnAW4t6UTRVxPHB4
