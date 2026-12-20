Result: partial: To build item 1 is built; the issue's probe `process::run("cat", [f"{tmp.path()}/p.txt"])` still fails (NK1102 `expects args to be Vec[String], but you're passing Vec[fs::Path]`) because an f-string with a `fs::Path` hole types as `fs::Path`, #2328
Files: crates/nikaia-std/src/runtime/paths.nika crates/nikaia-std/src/runtime/lowered/paths.rs crates/nikaia-std/src/runtime/lowered.rs crates/nikaia-std/std.contracts docs/specification/30-nikaia-tooling.md tests/compiler/tests/a_root_gives_its_directory_as_text_for_an_argument.nika tests/compiler/tests/a_root_gives_its_directory_as_text_for_an_argument.stdout tests/compiler/tests/a_root_for_a_walked_directory_keeps_its_names_inside.nika tests/compiler/tests/a_root_for_a_walked_directory_keeps_its_names_inside.stdout
Commit: fs::Root::path returns fs::Path, "." for Anywhere (ADR-raw-sinks-1 D12)
Body: root_path in runtime/paths.nika returns fs::Path (Dir(d) => d, Anywhere => "."); std.contracts signature and Part III 17 text follow; the new test reads the scratch file through `fs::read_to_string(f"{tmp.path()}/p.txt", fs::Root::Anywhere)` (prints hi) and prints `fs::Root::Anywhere.path()` (.), because the issue's process::run form waits for #2328; a_root_for_a_walked_directory_keeps_its_names_inside dropped its `?? return` / `?.` (now NK1216/NK1217 warnings) and re-recorded `Anywhere: .`
Part: #2326
Pushed: local c28b13d90113c6e4e23f57db40a044ef16471d10
Tests: a_root_gives_its_directory_as_text_for_an_argument --both-settings green, red on the old binary (NK1102 `A hole of this f"…" is fs::Path?`); a_root_for_a_walked_directory_keeps_its_names_inside --both-settings green; lower-std fixpoint clean; cargo fmt --check, clippy -p nikaia-std -D warnings, pre-push green
Gate: green
Deviation: the test reads the file through fs::read_to_string under Anywhere instead of the issue's `process::run("cat", [f"{tmp.path()}/p.txt"])`, which waits for the f-string type issue #2328
Found: none
Needs: #2328
Changelog: fs::Root::path returns fs::Path, never null: `.` for Anywhere, so `f"{root.path()}/x"` names the file the root opens for "x" (ADR-raw-sinks-1 D12).
Issue: broke I5: Done when's probe passes only once #2328 (the f-string's type) is fixed, but the issue names #2328 as out of scope and not as `Needs #2328`
Owner: none
Comment: #2328 Once #2326's change is in, `fs::Root::path` returns `fs::Path` and `process::run("cat", [f"{tmp.path()}/p.txt"])` fails only on this issue: NK1102 `process::run expects args to be Vec[String], but you're passing Vec[fs::Path]`. #2326's probe (prints `hi`) is the test to add here.
Friction: none
Disk freed: none (project-tests cache 837M, / 20G free, no new entry over 100 MB)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
Reviewed: e7ffa371175505d71f89cefdbcc06aa599fc4315744840248cde06a757b3a723
Needs: #2328
