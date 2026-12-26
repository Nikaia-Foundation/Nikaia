Result: blocked
Files: none
Commit: none
Body: The Found's own defect, nikaia-std at opt-level 0 in a dev build, was fixed by "build: nikaia-std compiled at opt-level 3 in every build, whatever the project's opt-level (ADR-002 D7)" (fcd1757c0, under #3490), and tests/compiler/tests/std_is_compiled_optimized_in_every_build pins it. On develop 862f29302, `nikaia build` of the Found's probe writes `[profile.dev.package.nikaia-std] opt-level = 3` and nothing for std's dependencies. What is left is the 2026-12-19 comment: std's dependency tree is still compiled at opt-level 0. Traced: Workspace::render in crates/orchestrator/src/project.rs (and cr_std_profile in comptime_driver.nika, which must match it so the compile of std is shared) names only nikaia-std, and a Cargo package override does not reach that package's dependencies.
Fixes: none
Pushed: none
Tests: probe p3489 (`fn main() throws { let mut i = 0 while i < 100000 { println(f"line {i}") i = i + 1 } }`, nikaia.toml with only [package]) built with $NIKAIA_OLD (862f29302); `cargo build -v` of its generated workspace into a fresh target dir shows nikaia_std=3 and every other crate at 0 (memchr, task_block, regex_automata, rayon, winnow, winnow_grammar, hashbrown, unicode_normalization, tether and the rest, 70 crates). The same run, with extra `[profile.dev.package.X]` lines added, shows that `rustls` and `windows-sys` (both in the lockfile) give no warning and only a name that is in no lockfile does: "warning: profile package spec `nosuchcrate` in profile `dev` did not match any packages".
Gate: green
Deviation: none
Found: std's dependency tree is compiled at opt-level 0 in a dev build (memchr, task-block, regex-automata, rayon, winnow and about 65 more; the generated root Cargo.toml has only `[profile.dev.package.nikaia-std] opt-level = 3`). Probe: the println loop above, built with `nikaia build` and no [build] table, then `cargo build -v` in target/nikaia/build gives opt-level=3 for nikaia_std and none (0) for every other crate. Traced: crates/orchestrator/src/project.rs Workspace::render and comptime_driver.nika cr_std_profile. There is no decision yet on how to reach the tree: (a) `[profile.dev.package."*"] opt-level = 3` needs no list, but it also covers a program's own native Rust dependencies and overrides the project's `opt-level` for them, which ADR-002 D6/D7 leave to the project; (b) one entry per crate in std's tree, named in the compiler, matches the comment's scope exactly, but the list has to be kept in step with nikaia-std's Cargo.toml and its feature-gated optional crates (a name missing from the program's lockfile makes Cargo print a warning on every build).
Needs: supervisor decision: how ADR-002 D7 extends to std's dependencies, `"*"` (native Rust dependencies of the program at 3 as well) or a list of std's dependency tree in the compiler (kept in step with crates/nikaia-std/Cargo.toml); then amend D7 and set #3489 ready
Changelog: none
Issue: broke I13: the issue's first item is already fixed (fcd1757c0) and pinned by a test, while the open part, std's dependencies, came only in a later comment, with no probe written out and no decision on the Cargo mechanism
Owner: none
Comment: #3490 The dev build's std at opt-level 3 (fcd1757c0) holds on develop 862f29302; std's dependency crates are still at 0, see #3489.
Friction: none
Disk freed: 381M scratch target removed; target/nikaia-project-tests 2.3G; / has 23G free (68% used); no cache entries over 100 MB created
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
