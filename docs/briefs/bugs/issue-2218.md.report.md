Result: done
Files: crates/nikaia-std/std.contracts crates/nikaia-std/src/compiler/check_core_pilot.nika crates/nikaia-std/src/compiler/lowered/check_core_pilot.rs crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/fs.rs tests/compiler/tests/fs_a_mapping_is_written_with_its_module.nika tests/compiler/tests/fs_a_mapping_is_written_with_its_module.stdout
Commit: fs::Mapped can be written as a type: a parameter, a let and a field take what fs::map gives
Body: Cause traced: std.contracts wrote `fs::map`'s result and the `self` of `fs::Mapped::deref`/`text` as bare `Mapped`, while the type's key is `fs::Mapped` (ADR-313 D3) and every other fs type is written with its module, so the value's Ty was `Mapped` and `named_fits` refused a written `fs::Mapped` (NK1102/NK1103/NK1106). Fix: the three signatures say `fs::Mapped`; `check_core_pilot` (a grammar entry over a mapping) accepts `fs::Mapped` beside `Mapped` (the other sites compare the last segment or both names already). With the checker passing, a struct holding one hit rustc (NK1343: `Mapped` lacks `Debug` and `Clone`, which every lowered struct derives): the runtime `fs::Mapped` now derives `Clone` (its pages are an Arc, so a copy is one more count, as `Bytes` is, ADR-373 D3) and has a `Debug` showing path and length. Rust added (std runtime, an existing platform type, for #557 / #125): `#[derive(Clone)]` and a 5-line `Debug` impl in crates/nikaia-std/src/fs.rs.
Fixes: #2218
Tests: new fs_a_mapping_is_written_with_its_module (both settings) passes; on $NIKAIA_OLD (HEAD 44ef610d1) it fails with NK1102, NK1103, NK1106; program tests bytes_a_* fs_a_mapping* fs_a_cut* fs_a_name* green; it bytes_owner:: io_under_a_lock:: mapped_text:: send:: map_seeds:: contracts:: comparison:: keeps:: mapped 178 passed; nikaia-std --lib fs:: 0 tests; lower-std fixpoint stable; fmt, clippy, pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: `fs::Mapped` can be written as a type: a parameter, a `let` or a struct field of type `fs::Mapped` takes what `fs::map` hands back, and a struct holding a mapping compiles (a copy shares the mapping).
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none (target/nikaia-project-tests 725M, / 12G free, no new entry over 100 MB)
Reviewed: 3443e6c5e39af8b9d8af9b5d5007835dd39974ea56ba48775ae8950768cf167c
Pushed: local 9ee9d57ee6043c6e8683745d2a2f9b93cdd6faf1
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
