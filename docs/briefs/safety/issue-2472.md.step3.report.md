Result: done
Files: scripts/commit.nika
Commit: commit.nika: its paths pass the raw path sink check by proof (ADR-raw-sinks-1 D11, D12)
Body: The report (from cli::args) and the listed files it hashes open under `fs::Root::Dir(".")`, so a report path must lie below the working directory (an absolute one there still works); the staged-digest copy of lowered.rs and the private index live in `fs::scratch()` instead of `mktemp` output.
Part: #2472
Changelog: scripts/commit.nika opens its report and the listed files under `fs::Root::Dir(".")` and makes its temporary files with `fs::scratch()` instead of `mktemp`.
Reviewed: 8682cc0a0a3de6c656a9416696a8a29d54a71897098482d635bf1ebd64085c44
Pushed: local 86f9982c8c7e2c99a0db6ce1e0d5e76bb2faf635
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
