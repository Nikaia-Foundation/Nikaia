Result: done
Files: scripts/release.nika scripts/status.nika
Commit: release.nika, status.nika: their paths pass the raw path sink check by proof (ADR-raw-sinks-1 D11, D13, D14)
Part: #2473
Changelog: scripts/release.nika and scripts/status.nika refuse a reports directory that is not a relative path below the working directory, open its files under `fs::Root::Dir(".")` and read its report names under a root joined to it; status.nika lists the directory with `fs::read_dir` instead of `ls`.
Reviewed: ba006d62ebf94dfff4c88c003b3b8d8b81773e092802e0e5d91efb9e60a8205e
Pushed: local b155bb37cb933483b94e33aa7c94be43c546ea1b
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
