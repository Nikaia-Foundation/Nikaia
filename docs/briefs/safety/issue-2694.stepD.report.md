Result: partial
Files: scripts/drive.nika
Commit: The driver proves the pids, git words and paths it hands process::run (ADR-raw-sinks-1 D18)
Body: A pid, a sha or path git printed passes through `drive_operand` (refuses a leading `-` or `/`, else throws); `realpath` is replaced by `drive_abs`, a path under the canonical cwd's root. NK1308 sites in drive.nika: 62 left.
Part: #2694
Tests: nikaia check scripts/drive.nika 0 errors; pre-push green
Reviewed: e0a9c91ba5c9303d338a195f15884107147c9c26bc7a8f4088c8cc902cf7ae33
Pushed: local a8424a67e25bc50df1b91e4a0eb6d9c33ce82546
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
