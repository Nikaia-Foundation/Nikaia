Result: partial
Files: tools/registry/src/check.nika tools/registry/src/main.nika tools/registry/nikaia.toml tools/registry/nikaia.contracts tools/registry/nikaia.derived tools/registry/nikaia.lock docs/specification/adr/adr-registry-1.md tests/compiler/tests/registry_check_static_runs_no_foreign_code.nika tests/compiler/tests/registry_check_static_runs_no_foreign_code.stdout
Commit: `registry check --static`: the verdict without running the package's code
Body: The workflow that merges computes the verdict again itself (ADR-registry-1 D3), so it needs one that runs no foreign code. Also: an entry that is a symlink, whose target Git keeps as a text like any file's, was accepted and is refused.
Part: #4612
Tests: registry_check_static_runs_no_foreign_code (new; its symlink case was accepted without the fix), registry_*, publish_*
Gate: green
Reviewed: 4d05dc291a387fe67ecd4cf746b89164171a6a7b69d7b480ea90e8f86b1259b5
Pushed: local 71fb14508822a401424af3fc2e5b4d20cd77979e
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDw69QkeTyDqdYwvAE5
