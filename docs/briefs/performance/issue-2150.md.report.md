Result: done
Files: crates/nikaia/src/emit/mod.rs crates/nikaia/src/contracts/trust.rs crates/nikaia/src/comptime_run.rs crates/nikaia-std/src/compiler/comptime_tree.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/comptime_tree.rs tests/compiler/tests/a_comptime_program_is_lowered_from_the_ledger_once.nika tests/compiler/tests/a_comptime_program_is_lowered_from_the_ledger_once.stdout tests/compiler/tests/a_comptime_program_of_two_files_is_lowered_from_the_ledger_once.nika tests/compiler/tests/a_comptime_program_of_two_files_is_lowered_from_the_ledger_once.stdout
Commit: A comptime's build-time program is lowered from the ledger its D2 rule derived, not inferred twice more
Body: New `emit::emit_program_inferred(parsed, build, own, checked)` (beside `emit_program`, which keeps its signature) hands the given ledger to `with_contracts` as `own_contracts` and the checked unit to the trust join (new `trust::analyse_checked`), so neither `Ledger::infer` nor `infer_package_checked` runs again. `ComputeHost::derived` now runs `infer_package_checked` and keeps the checked units with their unit indices in `derived_checked` when no package is absorbed; `lowered_alone(unit, derived)` (host trait in comptime_tree.nika gains the `derived` parameter, `comptime_driven` passes it) uses them where they are of `[unit]` and the library is `std` (ptr or ==, as check/host.rs keep plans do), else falls back to `emit_program`. Item 3: `lowered_units` re-ran the pass inside `trust::analyse_package`; it now takes `Option<&[Checked]>` and uses `analyse_package_checked` where `derived` ran over the same home units. The comparison item 1 asks: with the library `std` and no packages, `derived`'s ledger is `infer_package_checked(&[unit], std)`, the very call `Ledger::infer` makes, so it is the same ledger; the fallback keeps the emitter's own otherwise. Added Rust: one emitter entry, one trust entry, a host field and parameters (the emitter's move is #125).
Fixes: #2150
Tests: callgrind (blocking io, `check` on a comptime-value miss) of the issue's probe: 461,651,652 -> 346,682,164 Ir (-115.0 M), `infer_package_with` 238.8 M (4 calls) -> 118.9 M (2 calls); two-file package probe (`check src/main.nika`): 582,154,269 -> 510,786,493 Ir (infer_package_with 207.2 M -> 138.1 M). Byte identity: every one of the 21 tests/compiler/tests programs with a `comptime` item, checked as a loose file, plus the probe, a bounded-index probe, a two-file package and a package with a dependency (`nikaia build`), run with the old then new binary against a private emptied cache: the new binary wrote no build-time program whose text-keyed directory the old had not, outputs equal. New tests a_comptime_program_is_lowered_from_the_ledger_once and a_comptime_program_of_two_files_is_lowered_from_the_ledger_once pin the values (they pass on the old binary too: the change is cost only, output unchanged by design). `nikaia test --filter comptime` and the other comptime programs: 28 passed; `--lib emit::` ok; pre-push green.
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A `comptime` whose value is not in the cache derives its build-time program's ledger once: `nikaia check` of a one-file computed `comptime` costs 347 M instructions instead of 462 M.
Issue: complete
Friction: none
Disk freed: scratch cache and probe targets removed; target/nikaia-project-tests 2.0G, / 7.8G free, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Reviewed: cac3a86224299f4a58209f74a12f113722e1ee76fcdf82c3d21c594745b0ea8c
Pushed: local 384287b4c92cd687236330dea09925afd871bd74
