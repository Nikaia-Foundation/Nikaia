Result: partial
Files: scripts/drive.nika docs/supervisor.md tests/compiler/tests/drive_oom.nika tests/compiler/tests/drive_oom.stdout
Commit: drive.nika: a step red while the kernel ended a process for lack of memory runs once more alone (#5079)
Part: #5079
Body: Part 1 of the issue. The count is `oom_kill` of /proc/vmstat, not memory.events: it counts cgroup and global kills under cgroup v1 (this box has no memory.events) and v2. Every step of the short checks runs through drive_step_run / drive_step_alone; a killed step beside others waits until they are over, then runs alone, and only that run is judged.
Tests: drive_oom new (red on HEAD's drive.nika: no second run), drive_merge_check, drive_package, drive_check, drive_repair_check, drive_local_tests, drive_pin, drive_named_filters, drive_ledgers_tree, drive_watch, drive_take_shared, drive_changed, drive_scripts_only green
Gate: green
Changelog: none
Issue: complete
Reviewed: 41ca957d0eab35b0702ea9cf62e5d80947602a037e44327a715c23029cbbd09f
Pushed: local d714782d8f62fd14e7b1a63366866e1f183d69fe
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx9Pf4981GzyDtY1XA
