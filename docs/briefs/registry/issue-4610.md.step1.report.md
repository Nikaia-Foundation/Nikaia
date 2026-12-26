Result: partial
Files: packages/nkpkg/src/main.nika packages/nkpkg/nikaia.contracts packages/nkpkg/nikaia.derived packages/nkpkg/nikaia.lock crates/nikaia-compiler/src/project_git.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/nkpkg/lowered.rs crates/nikaia-compiler/src/lowered/nkpkg/lowered/main.rs crates/nikaia-compiler/src/lowered/project_git.rs crates/nikaia-compiler/src/nikaia.proofs
Commit: The fetch of a package's commit is nkpkg's, for the build and the registry
Body: `nkpkg::fetch` holds the git calls `project_git.nika` made for a package by `git` (init without templates, fetch of the one commit, checkout, no hooks, no password prompt), so that `registry check` fetches a new version exactly as the build does. The compiler keeps the cache directory and the rename. No change in behaviour.
Part: #4610
Tests: a_package_by_git (both settings), nkpkg's own tests
Gate: green
Reviewed: 1a7789be8faa82237a4ac5cb514a3d9e4d6cccd746149d8fbd791105f34712a2
Pushed: local db765adbb1aaa18757883ef5b99b1115983a9afb
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDw69QkeTyDqdYwvAE5
