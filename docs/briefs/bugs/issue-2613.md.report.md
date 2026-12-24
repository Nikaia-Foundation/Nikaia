Result: done
Files: .github/workflows/suite.yml
Commit: The build job builds every program std tree the tests use and saves the rlib cache before the shards start
Body: Traced: only compiler-0 saved, and only the trees of its own tests (run 49328237859: 2 trees saved), so the task-view and --cpu x86-64-v2/v3/v4 trees were compiled in every shard that ran their tests. The build job now builds those trees beside the solver's plain one (develop, rlib miss), prunes them as compiler-0 did and saves them in the background before the shards start; compiler-0's keep/save is gone; each shard with an exact rlib hit warns when it compiled nikaia-std.
Fixes: #2613
Tests: local: the warm step's script with target/fast/nikaia built the same tree hashes the tests build (task-view f13d87ca, x86-64-v2 998a0509, v3 af187e66, v4 9ecb2353, plain df8bcfe6) in 27 s; the shard check flagged the freshly compiled f13d87 tree; bash -n of the three new run blocks, YAML parses; pre-push green
Gate: green
Deviation: no tests/compiler test: a CI cache step cannot run in nikaia test; the new shard step "The program std came from the build job" is the check on the next develop push that changes std
Found: none
Needs: none
Changelog: CI: on a push that changes the program std, the build job builds all five std trees and saves them before the shards start; no shard compiles nikaia-std again (#2613).
Issue: fine; the issue's "five trees" were unnamed: plain, task-view = "yes", --cpu x86-64-v2/-v3/-v4 (x86-64 shares the plain tree), on arm64 plain and task-view only
Friction: none
Disk freed: none; target/nikaia-project-tests 2.2G, / 6.1G free; new cache entries over 100 MB: rlib trees 998a0509 381M, f13d87ca 382M, 9ecb2353 381M, af187e66 381M
Reviewed: cde137899def59d58fbcf87893a680bbe9b3792a692f2702ab262ff28cce6a23
Pushed: local 290daeaf1a1ed218577a5bcd5736975f5288adfb
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-12-15: auto-accepted (Result/Deviation as written)
