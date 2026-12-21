Result: done
Files: crates/nikaia-compiler/src/libraries.nika crates/nikaia-compiler/src/project_drive.nika crates/nikaia/src/libraries.rs crates/nikaia/src/project.rs crates/nikaia/src/lib.rs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/libraries.rs crates/nikaia-compiler/src/lowered/project_drive.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/libraries_flags.nika tests/compiler/tests/libraries_flags.stdout
Commit: libraries: a package's system libraries are checked and found in Nikaia (NK1224-NK1226)
Body: `libraries.nika` gains `libraries_checked` (NK1226 both ways), `libraries_link_flags` (`process::run("pkg-config", ["--libs", found_by])`; a missing program, `io::IoError::NotFound`, is the no-pkg-config NK1224; another error or a failed run is the not-found NK1224 with the error or stderr as its note) and `libraries_taken` (NK1225 over `filtered`), throwing `LibrariesRefusal::Refused`, which `project_drive.nika` rethrows as `ProjectDriveRefusal::Refused` so the host raises it as a refusal. Texts word for word from the Rust; flags kept once, in order. The host trait loses `check_libraries` and gains `extern_libraries(own)` (the parsed-tree listing, now in `project.rs`) and `library_entries(at)` (the manifest's `[library.*]` map). macOS is `host_triple()` containing `-apple-darwin` (was `cfg!(target_os = "macos")`). `crates/nikaia/src/libraries.rs` and its two `#[test]`s are gone; `tests/compiler/tests/libraries_flags.nika` runs the compiler's own `libraries.nika` with a `main` on the same inputs. Rust removed: 164 lines; Rust added: the 30-line listing moved into `project.rs` (for #557 / #125).
Fixes: #4025
Tests: libraries_flags (new) passes, fails before: `libraries_taken` does not exist at HEAD; `cargo test --profile fast -p nikaia --test it -- system_libraries` 6 passed; the NK1226, NK1224 (not found, and with no `pkg-config` on PATH) texts compared on a probe package with $NIKAIA_OLD: byte-identical; lower-std fixpoint clean; clippy -D warnings clean; pre-push green (expectations 930 tests)
Gate: green
Deviation: the issue named one host method, `extern_libraries`; the manifest's `[library.*]` entries are Rust's `Manifest` and reach Nikaia through a second, `library_entries(at)`, and macOS through the existing `host_triple()`
Found: none
Needs: none
Changelog: The system libraries of a package (`[library.x]`, `pkg-config`, NK1224-NK1226) are checked and found in Nikaia; `libraries.rs` is gone.
Issue: broke I9: item 2's one host method it named cannot hand the manifest's `[library.*]` entries, which live in Rust's `Manifest`, so a second host method was needed
Owner: none
Comment: none
Friction: none
Disk freed: scratch probes removed; target/nikaia-project-tests 458M (new entry over 100 MB: rlib/df8bcfe6… 423 MB), / 49G free
Reviewed: de71f9fa561bffd60c504df3b835710f0515afb25f1b351d743c1047bb386b76
Pushed: local b0adb248cb33d3bc4ca6803ec107011840ad4fc9
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgjRw4muv7VDzhwED8
Supervisor: 2026-12-18: auto-accepted (Result/Deviation as written)
