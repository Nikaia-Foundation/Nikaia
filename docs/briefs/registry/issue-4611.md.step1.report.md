Result: done
Files: crates/nikaia-compiler/src/nikaia.toml crates/nikaia-compiler/src/project_git.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/project_git.rs crates/nikaia-compiler/src/lowered/nkpkg/lowered.rs crates/nikaia-compiler/src/lowered/nkpkg/lowered/main.rs crates/nikaia-compiler/src/nikaia.proofs packages/nkpkg/nikaia.toml packages/nkpkg/nikaia.contracts packages/nkpkg/nikaia.derived packages/nkpkg/nikaia.lock packages/nkpkg/nikaia.proofs packages/nkpkg/src/main.nika packages/nkpkg/tests/a_commit_hashes_to_its_archive.nika packages/nkpkg/tests/a_commit_hashes_to_its_archive.stdout
Commit: nkpkg: the content hash of a package in a package of its own, which the compiler and the registry's tools both read
Body: `project_git_hash` moves unchanged in what it computes from the compiler to `packages/nkpkg` as `nkpkg::content_hash`, since `tools/registry` needs the same hash and cannot call into the compiler. The compiler calls it from `project_git.nika`. The package's test compares with a value computed apart from it, from the text of ADR-registry-1 D4.
Part: #4611
Reviewed: 18572bceb3a8eaadcffb915e8372619ffc2490cd12a33d1e79f32bd8f20d8c59
Pushed: local 3f3af75cab4ba565e94b2551337a34d7aff5fda6
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDw69QkeTyDqdYwvAE5
