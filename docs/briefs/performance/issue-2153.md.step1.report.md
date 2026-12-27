Result: done
Files: crates/nikaia-std/src/compiler/check_host.nika crates/nikaia-std/src/compiler/comptime_bundle.nika crates/nikaia-std/src/compiler/comptime_tree.nika crates/nikaia-std/src/compiler/grammar_run.nika crates/nikaia-std/src/compiler/ledger_defaults.nika crates/nikaia-std/src/compiler/ledger_items.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/comptime_bundle.rs crates/nikaia-std/src/compiler/lowered/grammar_run.rs crates/nikaia/examples/specification.rs crates/nikaia/src/assets.rs crates/nikaia/src/build_time.rs crates/nikaia/src/check/host.rs crates/nikaia/src/check/mod.rs crates/nikaia/src/comptime_run.rs crates/nikaia/src/contracts/mod.rs crates/nikaia/src/emit/mod.rs crates/nikaia/src/grammar_run.rs crates/nikaia/src/project.rs crates/nikaia/src/specbook.rs crates/nikaia/tests/common/mod.rs crates/nikaia/tests/it/build_time.rs crates/nikaia/tests/it/comptime_compiled.rs crates/nikaia/tests/it/grammar_at_build_time.rs crates/nikaia/tests/it/map_ledger.rs crates/nikaia/tests/it/map_seeds.rs crates/nikaia/tests/it/map_trust.rs crates/nikaia/tests/it/modules.rs crates/nikaia/tests/it/prove.rs crates/nikaia/tests/it/specification.rs crates/nikaia/tests/it/text_tiers.rs 
Commit: Workshop becomes BuildTimeDir (ADR-321 D19 as amended)
Body: Renames the compiler's type for the place build-time code is compiled in: Workshop to BuildTimeDir, Reads::workshop to Reads::build_time_dir, specbook::workshop to specbook::build_time_dir, defaults_workshop to defaults_build_time_dir, the tests' helpers, and every comment; no behaviour change.
Part: #2153
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Reviewed: 52cd31f8d031232807301c5f515e6afb38bee6e331289c4fdb559d1907f90057
Pushed: local 014db694fe03e4e617e1c4df4d89500ce6f25779
