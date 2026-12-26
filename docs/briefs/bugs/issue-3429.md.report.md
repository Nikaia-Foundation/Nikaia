Result: done
Files: scripts/commit.nika tests/compiler/tests/commit_dry_run_bytes.nika tests/compiler/tests/commit_dry_run_bytes.stdout
Commit: commit.nika reads the review's git diff as bytes, so a non-UTF-8 hunk no longer stops it
Body: commit_hunks read `git diff -U0` through process::run's captured stdout, which throws on bytes that are not UTF-8 (std.contracts process::run: "It fails ... where what it wrote is not UTF-8"), so `--dry-run` stopped at "Error: not valid UTF-8: git's standard output:6 (byte 115)" for a changed .stdin holding \xff. The new commit_git_lossy sends git's stdout to a scratch file, reads it with fs::read and Bytes::text_lossy (the review only shows the hunk headers), and removes the scratch. Test commit_dry_run_bytes builds a repo whose listed a.stdin gains `GET \xff`, runs the dry run (hunk listed) and the commit (subject logged).
Fixes: #3429
Pushed: local 56fa816662d233da2bdf04cf80970241558a8287
Tests: commit_dry_run_bytes failed with HEAD's scripts/commit.nika (`+ Error: not valid UTF-8: git's standard output:6 (byte 115)`), green after; nikaia test --filter commit_ in tests/compiler 12 passed; pre-push green (lowered-digest, derived, page-examples, expectations skipped: no compiler source staged)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: scripts/commit.nika lists the hunks of a file whose diff holds bytes that are not UTF-8 instead of stopping.
Issue: complete
Friction: none
Disk freed: none (target/nikaia-project-tests 1.9G, / 7.2G free, no new entries over 100 MB)
Reviewed: 98900fdd6e0b542061651e550f6801c0a3afa9a960515748ded9fa3fe5e80ca2
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
