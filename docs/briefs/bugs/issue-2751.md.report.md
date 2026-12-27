Result: done
Files: crates/nikaia-std/src/compiler/project_members.nika crates/nikaia-std/src/compiler/lowered/project_members.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/a_dependency_without_src_is_refused.nika tests/compiler/tests/a_dependency_without_src_is_refused.stdout
Commit: project_members: a package without a src/ folder is refused like an empty one, not a raw error
Body: Probe (app with `[dependencies] demo = { path = "../demo" }`, demo holds nikaia.toml and nikaia.contracts, no src/, `nikaia run` in app) printed `Error: cannot read …/demo/src` plus "Caused by: no such file or directory" and a Rust backtrace, exit 1, on develop b3b0dd31b. Traced cause: `project_members_crate_root_of` (project_members.nika) turned the failed `fs::read_dir` into `ProjectMembersRefusal::Unreadable`, which the host prints as an anyhow error. Now `fs::metadata` checks src/ first: missing gives the refusal `…/src is not there, so there's nothing to build.` and a src/ that is not a folder gives `…/src is not a folder, …`, both with the same help as the empty-src refusal. Exit code stays 1.
Fixes: #2751
Tests: new test a_dependency_without_src_is_refused (missing src/ and empty src/) failed on the unfixed binary (raw Error and backtrace) and passes now with --both-settings; lower-std reached its fixpoint (second build changed no lowered file); pre-push green; cargo clippy --all-targets -D warnings clean
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A path dependency without a `src/` folder now gets the same refusal as one with an empty `src/`, not a raw error with a backtrace (#2751)
Issue: wrong I7: the cause is not in modules.rs `modules_package_at`; it is in project_members.nika `project_members_crate_root_of`, which mapped the failed read_dir to an Unreadable error
Owner: none
Comment: none
Friction: none
Reviewed: 1a6dc89776b7d02dc1c8bf98fd2b649cd0f0d670ceb66f4d31a5b9f33f868ed5
Pushed: local 6f5941d5991a8fbb9ac76b6cf3efe14b3718067e
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Disk freed: none (target/nikaia-project-tests 2.2G, / 15G free, no new cache entry over 100 MB)
