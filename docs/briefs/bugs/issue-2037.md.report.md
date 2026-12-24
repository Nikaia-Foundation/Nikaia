Result: done
Files: crates/nikaia-std/src/compiler/project_drive.nika crates/nikaia-std/src/compiler/lowered/project_drive.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/rustc_store_records_a_c_library.nika tests/compiler/tests/rustc_store_records_a_c_library.stdout
Commit: The rustc store records every crate type: a c-library's shared library and archive are reused
Body: project_drive_rustc_outputs names each --crate-type's linked file (bin, lib/rlib, staticlib lib<made>.a, cdylib/dylib lib<made>.so or .dylib on an Apple target; Windows and wasm stay a miss), takes --crate-type lists and --crate-type=/--target= forms, and gets the target from --target or the host line of rustc -vV, now read once (project_drive_rustc_toolchain) for both the outputs and the key; the key's text is unchanged, so existing entries stay valid. Probe: examples/c-library copied, `nikaia build` twice with target/ wiped and NIKAIA_WRAPPER_TRACE=<file>: before `wordtally rustc ran` both times, now `wordtally rustc ran` then `wordtally rustc reused` (ADR-021 D14, 2026-11-18 addition).
Fixes: #2037
Pushed: local 789592d712a7b5d11b9314a388097aa53f40b43c
Tests: new rustc_store_records_a_c_library fails on $NIKAIA_OLD (second line `tally rustc ran`), passes now with --both-settings; rustc_runs_once_on_the_same_rust and rustc_store_reads_only_below_the_generated_sources green; lower-std fixpoint stable; pre-push green
Gate: green
Deviation: the Done-when probe `scripts/java_binding.nika` skips on this host (javac 21, needs 22), so the same check ran as two `nikaia build`s of a copy of examples/c-library with the trace on
Found: none
Needs: none
Changelog: The rustc store (ADR-021 D14) now records every crate type: a `c-library` package's shared library and archive are reused when the Rust came out the same.
Issue: complete
Owner: none
Comment: none
Friction: NIKAIA_WRAPPER_TRACE is a path, not a flag; `NIKAIA_WRAPPER_TRACE=1` silently wrote a file named `1` into the repository root
Disk freed: none (target/nikaia-project-tests 560M, 16G free, no new cache entry over 100 MB)
Reviewed: 5d44d095974250b7b92c74465dfa4f00abf98778ece00bc3559ee8dadf3e85a9
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-11-21: auto-accepted (Result/Deviation as written)
