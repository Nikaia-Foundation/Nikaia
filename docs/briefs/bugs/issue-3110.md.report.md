Result: done
Files: crates/nikaia-compiler/src/emit_seeds.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/emit_seeds.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia/src/check/mod.rs crates/nikaia/src/contracts/mod.rs crates/nikaia/src/project.rs crates/nikaia/tests/it/errors_lowering.rs crates/nikaia/tests/it/send.rs tests/compiler/tests/std_sources_need_no_tether.nika
Commit: Check the compiler package in 253 s: seeds as a worklist, the package's facts once per pass
Body: `nikaia check --tethers crates/nikaia-compiler/src/ty.nika` took 642 s wall on 4 cores at 5bbe64e01 (gdb samples every 30 s). Two quadratic costs: `emit_seeds_reached` (emit_seeds.nika), run once per unit, closed over all items in rounds of linear scans (34 of 40 emit-phase samples); and the per-unit walks of the ledger pass (`contracts::InferHost::checked_units`), the project check (`project::check_ahead` -> `CheckHost::check_against`) and the `--tethers` propagation (`project::tethers_report`) ran with no `PackageFacts`, so `check_core_returned_beside` read every file of the package again for each unit (18 of 80 samples). Now `emit_seeds_reached` is a worklist over name indexes, and those three passes build `check::PackageFacts` once (#2685's facts, as `sysroot` already did) and hand it to each unit's walk. Rust touched: plumbing only (`check_for_the_ledger`, `Around::package`, `propagation_against_in`, `propagation_library`). Output of the probe byte-identical before and after.
Fixes: #3110
Tests: probe 642 s -> 352 s (seeds only) -> 253 s (both), stdout identical, prover line unchanged; nikaia test --both-settings --filter tether 8/8 and --filter package 37/37; cargo test --lib project:: check:: contracts:: ok; it errors_lowering:: send:: 43 ok; clippy, cargo fmt, pre-push green; lower-std fixpoint holds
Gate: green
Deviation: no new test pins the time: a stdout test cannot fail on a slow check, and the whole compiler package (253 s on 4 cores) beside the suite's tests would sit at the 300 s limit; std_sources_need_no_tether's comment carries the new figure instead
Found:
Needs:
Changelog: `nikaia check` of a large package is about 2.5 times faster: emit seeds closed as a worklist, the package's facts made once per pass (#3110)
Issue: wrong I7: the cause named (the prover walk on one core) was already parallel since #3112; gdb samples showed emit_seeds_reached and the per-unit re-reading of the package (check_core_returned_beside without PackageFacts) instead
Comment: #3110 Measured at 5bbe64e01 with gdb samples: 642 s wall on 4 cores, the emit's seeds (emit_seeds_reached, per unit) and per-unit re-reads of every file (check_core_returned_beside with no PackageFacts in the ledger, project-check and tethers passes) the cost; after the fix 253 s, same output. A timed guard of this check is the supervisor's choice.
Friction: none
Disk freed: none; target/nikaia-project-tests 2.6G, / 4.6G free; new entry over 100 MB: rust-library-user/4f4ab0b6 651 MB
Reviewed: b61b0241c0ec016ec90dfbf9a58630acfec36f99764cbfdd19bbcdb81a088c67
Pushed: local 99284b01c4d8e2d6eaf0c9e21b930079b5de9ca1
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-12-15: accepted; no timed guard (a stdout test cannot pin time; the figure in std_sources_need_no_tether's comment is enough)
