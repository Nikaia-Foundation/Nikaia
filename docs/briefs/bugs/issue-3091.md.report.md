Result: partial
Files: crates/nikaia-std/src/compiler/ledger_items.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/ledger_items.rs crates/nikaia/src/contracts/mod.rs crates/nikaia/src/contracts/panics.rs crates/nikaia/src/bounds.rs crates/nikaia/src/main.rs tests/compiler/tests/a_caught_error_field_is_proved_once.nika tests/compiler/tests/a_caught_error_field_is_proved_once.stdout
Commit: The ledger checks the units again against the error sets throws gives before the panics proof
Body: ledger_infer_package runs infer_throws on a copy of the ledger before infer_panics, and runs check_units again where that copy names an error set the ledger left open. So the panics proof hashes the facts the lowering's check finds (whole_fields/whole_types with `error.offset` of a bare `throws` error), and the lowering takes that proof (ADR-prover-loops-v1 D16). A unit proved with its tests is checked against the typed copy. NIKAIA_PROVER_COUNTS adds "N units walked through loops" (bounds::walked_through_loops), which the test reads. Rust added for #557/#125: the counter, the InferHost infer_panics signature and panics::infer's `typed` parameter.
Part: #3091
Tests: new tests/compiler/tests/a_caught_error_field_is_proved_once (both settings, green; with the re-check disabled it failed: `+ 2 units walked through loops` / `- 1`); it -- prove_loops 15/15; contracts::panics lib; clippy -D warnings clean; lower-std fixpoint (only lowered/ledger_items.rs and lowered.rs changed, no ledger or nikaia.proofs change); benches/lowering `nikaia lower --no-cache` walks 3 units, was 4 (2026-12-14, uncommitted tree on develop)
Gate: green
Deviation: the decision says to check again after infer_throws; since the panics proof runs before infer_throws, a check after it could not give one proof, so throws runs first on a copy and the check runs on that copy before panics; the real infer_throws keeps its place
Found: benches/lowering's tested unit (lib with `documents`/`load`/`parse`/`read`, which have a `limits: Limits` option) is still proved twice: the ledger's question holds the option's default as `default: ""`, while the lowering's holds `default: "Limits { alias_nodes: 10000, bytes: 4294967295, depth: 128 }"`; traced: ledger_evaluate_defaults (crates/nikaia-std/src/compiler/ledger_items.nika, ledger_infer_package) fills computed config defaults with a comptime build after infer_panics, and the walk reads option defaults (bounds_matched.nika bm_read_params), so ledger_digest rightly differs; probe: `cd benches/lowering && NIKAIA_PROVER_COUNTS=1 nikaia lower --no-cache -o /tmp/m.rs src/main.nika` prints `3 units walked through loops`, should print 2 (issue #3091 Done when: each unit proved once); no decision yet: evaluate defaults before infer_panics (needs the comptime build on a ledger without keeps/touch), or prove the tested unit after ledger_evaluate_defaults
Needs: supervisor decision on where computed config defaults are evaluated relative to the panics proof (Found line), for #3091's last unit
Changelog: Fixed | The lowering takes the ledger's proof of a unit that reads a field of an error caught from a bare `throws` of its own package, instead of proving it again (#3091).
Issue: ok (I7 cause confirmed: whole_fields 162 vs 163 at the two questions; a second, separate cause, config defaults, holds the tested unit)
Comment: #3091 The whole_fields cause is fixed (throws on a copy, units checked again before panics); the tested unit of benches/lowering still misses because ledger_evaluate_defaults fills `limits`' default after the panics proof: 3 walks, was 4.
Friction: none
Disk freed: none; target/nikaia-project-tests 1.8G, / 4.4G free, no new cache entry over 100 MB
Reviewed: b3c3d45c7de9ae7e67de8a8d79495fa31b9d51c889083d02473d617caa27d62b
Pushed: local 5e814c1e90a459254d5d09ed9be24eb28d05a548
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-12-14: accepted partial; the config-defaults unit is filed as #3812 (ready) with the order decided there.
