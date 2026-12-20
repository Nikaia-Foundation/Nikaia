Result: partial
Files: packages/yaml/nikaia.proofs packages/yaml/tests/bounds.nika packages/yaml/tests/facade.nika tools/kani.nika tools/spec-coverage.nika tools/strategy-search.nika 
Commit: tools and packages: process::run calls moved to process::command (ADR-process-command-v1 D6)
Part: #4274
Body: 7 calls in tools/kani.nika, spec-coverage.nika, strategy-search.nika and packages/yaml/tests/{bounds,facade}.nika, by tools/process-command.nika. Same findings but the call's name; the tests naming the tools pass, yaml's facade passes, yaml's bounds is red on HEAD's binary too (yaml's src/main.nika counts 109 operations, the expectation 107).
Reviewed: 2d5e118e5aafa480bb3960f122f1a295ceec8c38a26b9aa4c23079c5b35cbaf7
Pushed: local c975446f485b45c1f9a4a50c298c1d310d742ef1
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
