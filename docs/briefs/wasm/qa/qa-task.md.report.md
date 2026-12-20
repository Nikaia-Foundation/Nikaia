Result: done
Files: crates/nikaia/src/project.rs crates/nikaia-compiler/src/project_drive.nika crates/nikaia-compiler/src/lowered/project_drive.rs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/logic/lowered.rs crates/nikaia-compiler/src/lowered/logic/lowered/sv_simplex.rs
Commit: A WebAssembly module is built under its project's tag in the shared directory
Body: the tests of one batch build a library of one name (`vcfcheck`) in parallel; Cargo's `vcfcheck.wasm` in the shared rlib tree was replaced by another test's build before `project_drive_c_library` copied it (wrong exports, missing `vcfcheck_past`). The module's crate is now `<name>_<tag>` like a program (`bin_name`) and the copy gives it `<name>.wasm` back. The logic/ lowered files are lower-std's regeneration of HEAD.
Pushed: local c3dfc4377dd27bee083259de0b3116560d670c1b
Tests: wasm filter, both settings: 6 passed twice. The race is timing-bound, so no fails-before run (the fix removes the shared file name).
Gate: green
Deviation: none
Found: C libraries (non-wasm) in the shared tree have the same file-name collision (`lib<name>.so`), left as is: renaming a shared object changes its soname; no probe of a failure.
Needs: none
Changelog: none
Issue: complete
Owner: none
Friction: none
Disk freed: none
Reviewed: fde8ffdcf4ab0e6b0310936a3b9af9e91272341aeeb3faadf193b1a408fd3320
Attribution:
Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDuaBq79iLDvmojLDGR
