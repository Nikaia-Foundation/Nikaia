Result: done
Files: scripts/move_tests.nika scripts/analysis_scale.nika scripts/syntax.nika scripts/facts-collect.nika
Commit: move_tests, analysis_scale, syntax, facts-collect: their paths pass the raw path sink check by proof (ADR-raw-sinks-1 D11, D13, D14)
Part: #2473
Changelog: scripts/move_tests.nika and scripts/analysis_scale.nika refuse a path argument that is not relative below the working directory and open it under `fs::Root::Dir(".")`; syntax.nika reads the example tests under a root joined to tests/compiler/tests; facts-collect.nika opens the debriefs it finds under `fs::Root::Dir(".")`.
Reviewed: b4f8294e6170ca9286e4a39e79f73082566cff914037dac163077c55b93e9406
Pushed: local 0fbdb8fa03b4d80c56dad0339723739c7dac790b
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
