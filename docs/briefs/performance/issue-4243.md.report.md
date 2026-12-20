Result: done
Files: crates/nikaia-compiler/src/manifest.nika crates/nikaia-compiler/src/project_settings.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/manifest.rs crates/nikaia-compiler/src/lowered/project_settings.rs crates/nikaia/src/main.rs crates/nikaia/src/manifest.rs crates/nikaia/src/project.rs docs/specification/30-nikaia-tooling.md guide/command-line.md tests/page-examples/EXPECTED.txt tests/compiler/tests/release_builds_the_program_optimised.nika tests/compiler/tests/release_builds_the_program_optimised.stdout
Commit: nikaia run and build take --release: the target's [build.<target>] table, else opt-level 3
Body: The choice is Nikaia: `manifest_codegen_for` (manifest.nika) gives the table a build uses (the manifest's `[build.<target>]`, else `opt-level = "3"` under `--release`, else none) and `ProjectWords.release` carries the switch; Rust adds only the clap flag on `build`/`run` (a flag needs clap, builder-facts *Scripts*) and passes `words.release` to `Manifest::codegen_for`, whose three driver callers (runs_without_cargo, cargo_workspace, codegen) now see it. A release build of a file or project thus takes Cargo's path with `opt-level = 3` in `[profile.dev]`; the shared target and compiled `std` are keyed by the codegen table, and `ran_key` (run again unchanged, #2421) by the settings, so release and plain builds keep their own entries. Not in `choices_key`: nothing lowered changes. Measured (callgrind, `benches/map/linear.nika lin 413` run as a single file, HEAD 0f9e45e8f + this change, 2026-12-20): plain 953,462,990 Ir, `--release` 101,914,462 Ir (9.4x), same checksum.
Fixes: #4243
Tests: new tests/compiler/tests/release_builds_the_program_optimised (file `run --release`, project build plain/release, project `run --release`, a table's `opt-level = "s"` kept) passes --both-settings, and failed on $NIKAIA_OLD (`unexpected argument '--release'`); `nikaia test --std --filter release_builds_with` (the new manifest.nika test block) passes; spec drift example unchanged; page-examples report gains guide/command-line.md #7 lowered (EXPECTED.txt updated); cargo test -p nikaia --lib manifest:: passes; clippy clean; by hand the single file's kept project Cargo.toml has `opt-level = 3` under `[profile.dev]`.
Gate: green
Deviation: `nikaia bench` takes no `--release`: the command does not exist in the CLI (only Part III 14.4 specifies it), so the switch is on `run` and `build` and the specification names it for those two only.
Found: none
Needs: none
Changelog: `--release` for `nikaia run` and `nikaia build` - builds the program's own code with the target's `[build.<target>]` table, or at `opt-level = 3` where there is none, a single file outside a project included; the guide's command-line page explains fast builds.
Issue: broke I4a: *To build* item 1 gives `nikaia bench` a `--release`, but the CLI has no `bench` subcommand (Part III 14.4 only specifies it), a claim the code did not back
Owner: none
Comment: none
Friction: none
Disk freed: the measurement run's kept project in ~/.cache/nikaia/run removed; target/nikaia-project-tests 1.4G, / 20G free (72% used), no new cache entry over 100 MB
Reviewed: 3ba620b6b6c4bd9be3cf47ac946397c7c33a5195a44a58abf3ac6e8b9d2a4d47
Pushed: local f3351c5fcb297292aa8f12fe7fdddbb8a600d4c0
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Supervisor: 2026-12-20: auto-accepted (Result/Deviation as written)
