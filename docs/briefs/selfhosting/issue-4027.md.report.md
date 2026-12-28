Result: done
Files: crates/nikaia-compiler/src/fmt.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/fmt.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia/src/fmt.rs crates/nikaia/src/main.rs crates/nikaia/src/migrate.rs tests/compiler/tests/fmt_picks_the_package_files.nika tests/compiler/tests/fmt_picks_the_package_files.stdout
Commit: fmt: find, check and write the files of `nikaia fmt` in Nikaia (fmt_run, fmt_sources_under)
Body: `fmt.nika` gains `fmt_run`, `fmt_sources_under`, `trait FmtHost` (methods `sync`, since the Rust host is synchronous) and `enum FmtRefusal { Refused, Failed(doing, why) }`; `fmt.rs` keeps `format` and its helpers plus `Host` (format, `Layout::resolve`) and the error mapping `thrown`/`refusal` (the `project.rs` `Manifests::error` pattern over the generated `__NikaiaThrows_FmtRefusal__io_IoError`); `main.rs` runs `fmt_run` under `block_on` (it is async: `fs::read_to_string`/`fs::write` are); `migrate.rs`'s `keeps_in_package` calls `fmt_sources_under` in place of the deleted `sources_under`. Messages and exit codes unchanged; only the cause under `Error: cannot read X` is now std's wording (`no such file or directory: X` for `No such file or directory (os error 2)`).
Fixes: #4027
Tests: new `fmt_picks_the_package_files` passes under --both-settings, its `.stdout` recorded with the old Rust `fmt` ($NIKAIA_OLD behaviour, the reference) before the move; `it -- fmt::` 17 passed; tests/compiler `migrate_views3*` (14), `fmt_holds_over_std_the_examples_and_the_packages`, `fmt_holds_over_the_compiler_part_1_of_4` ok; clippy clean; lower-std fixpoint; pre-push green (expectations 945)
Gate: green
Deviation: item 1's test drives `fmt_sources_under` through `nikaia fmt --check` (a scratch package with every file unformatted, started in a subdirectory, plus a named directory) and prints the paths it names, since a tests/compiler program cannot call a function of nikaia-compiler
Found: none
Needs: none
Changelog: `nikaia fmt` finds, checks and writes its files in Nikaia (`fmt_run` in `fmt.nika`); the Rust adapter keeps only the parse and the guard.
Issue: broke I9: item 1 orders a test that "prints `fmt_sources_under`'s list", which a tests/compiler program cannot call; it was built through the command
Friction: none
Disk freed: none (target/nikaia-project-tests 579M, / 48G free, no new cache entry over 100 MB)
Reviewed: c04e60ff1514b9a1bc5e7e6463b173bd7d9122d8f5120a36a1695de91ea7e103
Pushed: local 2a0637d888d3d6542424f2e6bf5f4d78d8e32dfa
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgjRw4muv7VDzhwED8
Supervisor: 2026-12-19: auto-accepted (Result/Deviation as written)
