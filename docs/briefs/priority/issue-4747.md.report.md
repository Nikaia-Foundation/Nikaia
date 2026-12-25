Result: done
Files: crates/nikaia-compiler/src/diagnostics.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/diagnostics.rs crates/nikaia/src/diagnostics/mod.rs crates/nikaia/src/project.rs crates/nikaia/tests/it/diagnostics.rs tests/compiler/tests/guide_web_library_example_builds_without_a_warning.nika tests/compiler/tests/guide_web_library_example_builds_without_a_warning.stdout
Commit: What rustc says of another crate is not placed in the program
Body: `command` is a parameter of `Cap::apply` in crates/unsafe/child-usage/src/cap.rs, unused off Unix. Cargo relays rustc's messages for every path crate, and translate_units looked each byte offset up in the program's map without asking which crate it was about, so a warning of `std` landed on a line of the program. Now `diagnostics_of_entry` (diagnostics.nika) compares the message's `manifest_path` with the manifest generated for the entry package; a message of any other crate keeps no place, so its warning is dropped (as an unplaced warning already was) and its error is still shown, without a line of the program. This also covers another Nikaia package of the build. The 12 warnings rustc gives `std`'s crates on wasm32-unknown-unknown are left in their code; none reaches the user. Hand-written Rust changed is the plumbing in diagnostics/mod.rs and project.rs (the entry's name passed through); the decision is Nikaia.
Fixes: #4747
Tests: the new test builds the page's own manifest and library under `--deny-warnings` and prints no warning, and a real unused variable is still shown at its line; on $NIKAIA_OLD it fails with "Unused variable: `command`" at src/main.nika:49:17. Because `--deny-warnings` covers the checker's warnings only, not rustc's, the test also prints every warning line. Passed: `it` diagnostics, catch_handler, ignore_pattern (27); `nikaia test` filters wasm_library 16, guide_ 2, deny_warnings 1, rust_library 6; clippy, fmt, lower-std fixpoint, pre-push (expectations 1111). An error in another package of the build was not probed
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Fixed: a rustc warning about `std` or another crate of the build is no longer shown at an unrelated line of the program; the example of guide/web-library.md builds for `wasm32-unknown` with no warning (was "Unused variable: `command`").
Issue: wrong I7: `command` is not in generated entry code, it is a parameter in std's crate child-usage, placed in the program because the source map was asked by byte offset alone
Friction: none
Disk freed: none (nikaia-project-tests 5.0G, 35G free; new entries over 100 MB: rust-library-splice/b30b35bf 905 MB, rust-library-user/b30b35bf 946 MB)
Reviewed: d643ac425811e21aed55e4e9d07faaac6b73a9ae07dd54133e79281f7684de91
Pushed: local 67bfc958c2ff4d26dded38299a86f7a4ccc90d3e
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgfVHvTvK1rSAvcPZH
