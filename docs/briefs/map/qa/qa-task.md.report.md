Result: done
Files: none
Commit: none
Body: both red tests (bench_history_marks, bench_history_progress) came from 519184fc (chart draws instruction counts; stale marks.stdout, unused loop variables in tools/bench-history.nika). Already fixed on origin/develop by 25990a68 and 0d2ced58; with them merged both tests pass. Nothing committed here.
Fixes: none
Pushed: none
Tests: bench_history_marks and bench_history_progress ok on origin/develop's tools and tests
Gate: green
Deviation: a trial merge of origin/develop conflicts in crates/nikaia-std/src/compiler/lowered.rs (generated; lower-std rewrites it); aborted, so the driver's merge must regenerate it
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none
Attribution:
Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR6czTQ6zGvP8DbqM7M
