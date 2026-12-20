Result: done
Files: crates/nikaia-std/src/compiler/emit_entry.nika crates/nikaia-std/src/compiler/emit_sums.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/emit_entry.rs crates/nikaia-std/src/compiler/lowered/emit_sums.rs crates/nikaia-std/src/compiler/lowered/lsp.rs crates/nikaia-std/src/compiler/lowered/project_drive.rs crates/nikaia-std/src/compiler/lowered/project_members.rs crates/nikaia-std/src/compiler/lowered/project_tests.rs crates/nikaia-std/src/error.rs crates/nikaia-std/src/task.rs tests/compiler/tests/a_supervised_fatal_error_in_a_sum_reaches_its_arm.nika tests/compiler/tests/a_supervised_fatal_error_in_a_sum_reaches_its_arm.stdout
Commit: A box holding an error sum opens it to its members (holds, opened, handed, a supervisor's hand-over)
Body: std gains `error::Members` (a generated sum's member, read or taken out) and `error::sum::<T>()`, a registry `main` fills with every sum without lifetime parameters; `holds` looks through Raised/Handed/sum recursively, `opened` peels layer by layer, `handed` asks the member, and `task::crossed` opens a sum to its member so a supervisor's `Handed` (and a pool task's `Carried`) keeps the fatal member instead of dropping it (the real cause: `itself` was None, since only `Doom`, not the sum, is registered to cross). The emitter (`emit_sums.nika`, `emit_entry.nika`) writes the impl and the registration; lowered std sums gain the impl.
Fixes: #1372
Pushed: local e45a7c61a52793ca86faafd591a47ed3578ca1ac
Tests: new tests/compiler a_supervised_fatal_error_in_a_sum_reaches_its_arm (both settings ok; fails on the before binary: prints `Error: doom`); it process_exit:: supervis join_ detached 33 ok; tests/compiler --filter supervis/fatal/join ok (both settings); clippy, fmt, pre-push green; lower-std fixpoint clean
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A `catch` arm naming a supervised child's fatal error now takes it when the child also threw `io::IoError` (the error travelled in a sum the box hid)
Issue: broke I7: the issue named holds/opened/handed only; the hand-over also lost the error earlier, in `task::crossed`, which kept only registered types and dropped the sum, so `Handed::itself` was empty
Owner: none
Comment: none
Friction: none
Disk freed: none (target/nikaia-project-tests 485M; / 21G free; no new cache entry over 100 MB)
Reviewed: dccce391dca618eb68b6fbc0b9494591b73d95f2d8aa753597ea6358ef6e8f78
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
