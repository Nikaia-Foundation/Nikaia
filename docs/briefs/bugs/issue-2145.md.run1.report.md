Result: blocked
Body: `check` and `test` agree by construction. A test program is built as its own package whose manifest names only the tested package: `project_tests_program_manifest` (project_tests.nika:254, read by `packages_of_file` in project.rs) for `check`, and the `[dependencies]` text `nikaia test` writes (project_tests.nika:895, 1057). Neither copies the package's own `[dependencies]` (traced). ADR-269 D22 says only that a test program "may `use` the package, as an integration test does", and says nothing about the package's dependencies.
Pushed: none
Tests: probe run on $NIKAIA_OLD (HEAD c9c51bddb): `nikaia check tests/other.nika` and `nikaia test` both give NK1341; nothing built or committed
Gate: green
Deviation: none
Found: A test program `tests/NAME.nika` cannot `use` a dependency of its own package (no decision yet). Probe: package `pk` (nikaia.toml `[package] name = "pk" version = "0.1.0"`, src/lib.nika `pub fn secret() -> i64 { 42 }`); package `user` (nikaia.toml `[package] name = "user" version = "0.1.0"` `[dependencies] pk = { path = "../pk" }`, src/main.nika and tests/other.nika both `use pk` / `fn main() throws { println(f"{pk::secret()}") }`, tests/other.stdout `42`). In user/, `nikaia check src/main.nika` gives `Checked src/main.nika`, but `nikaia check tests/other.nika` and `nikaia test` both give `error[NK1341]: There's no dependency called `pk`.` at tests/other.nika:1:1, with help "Add it to the project's `[dependencies]`", where it already is. This is by construction (traced): the test program's manifest, `project_tests_program_manifest` and the `[dependencies]` text in project_tests.nika:895/1057, names only the tested package. ADR-269 D22 ("may `use` the package, as an integration test does") does not say whether a test program also reaches the package's `[dependencies]`, as a Cargo integration test does. Expected once decided: either `42`, or a refusal whose help does not tell the user to add a dependency that is already there.
Needs: supervisor decision
Changelog: none
Issue: wrong I5: `nikaia test` refuses the same file with the same NK1341, so the Found's expected result ("as `nikaia test` does") has no reference run behind it; wrong I7: the cause is not check's member resolution in project.rs: both commands deliberately build a test program under a manifest that names only the package (project_tests_program_manifest)
Owner: none
Comment: none
Friction: none
Disk freed: none (target/nikaia-project-tests 560M; / 17G free; no new cache entry over 100 MB)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Needs: #2686
