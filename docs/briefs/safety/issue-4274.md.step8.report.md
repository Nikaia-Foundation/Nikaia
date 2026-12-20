Result: partial
Files: scripts/agent.nika scripts/analysis_cost.nika scripts/analysis_scale.nika scripts/batch.nika scripts/check-spec-blocks.nika scripts/commit.nika scripts/cycle.nika scripts/drive.nika scripts/fixed-issues.nika scripts/gate.nika scripts/issue-check.nika scripts/java_binding.nika scripts/ledgers.nika scripts/lower_mine.nika scripts/native_build.nika scripts/perfgate.nika scripts/pre-push.nika scripts/probe.nika scripts/prover_fuzz.nika scripts/raw_sink_variants.nika scripts/release.nika scripts/slot.nika scripts/solver.nika scripts/status.nika scripts/tokenspeed.nika scripts/unproved.nika 
Commit: scripts: process::run and process::spawn calls moved to process::command (ADR-process-command-v1 D6)
Part: #4274
Body: 558 calls in 26 scripts moved by tools/process-command.nika (one inside an f-string's braces in drive.nika by hand, and two clones commit.nika no longer needs); scripts/scratch-root.nika is left: it matches the text `process::run(` of the scratch-root idioms it checks (ADR-raw-sinks-1 D12, D13), which moves with the tests. Each script checks with the same findings as before but the call's name; the 107 tests naming them pass.
Reviewed: 30345d2706674d3d51c7e5fb55a41707ec9ee9d73f8f93de2b823c4917ab8a57
Pushed: local c26f743205bd9f412b8dbb00081c85dc8f19c2d7
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
