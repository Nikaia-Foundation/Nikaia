Result: done
Files: crates/nikaia-compiler/src/emit_contracts.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/emit_contracts.rs crates/nikaia/src/check/host.rs crates/nikaia/src/check/mod.rs crates/nikaia/src/emit/mod.rs crates/nikaia/src/sysroot.rs
Commit: Hand the ledgers' method indexes to the emitter's keep plans and the walk's tether host
Body: Per-site count of a cold lower-std (temporary track_caller logger in lowered ty.rs method_index, not committed), calls / on >=5k-function ledgers / summed ms, before -> after: emit/mod.rs:1103 ContractsHost::buffer_plans 684/288/1436 -> 0; check/mod.rs:412 walked without package facts 158/20/133 -> 72/0/17; check/host.rs:489 tethered None path 158/20/110 -> 0; emit/mod.rs:848 Emitter own index 74/20/109 -> 6/0/0.1; keeps.rs keeps_infer own+library 92/4/34 -> 60/4/27 (once per package, unchanged); check/mod.rs:254-255 PackageFacts::of 66/7/48 -> 50/7/45; contracts/keep.rs:238-239 infer 46/2/16 -> 30/2/12; tether.rs:132/:163 0 calls (not reached by lower-std). Changes: EmitContractsHost::buffer_plans/propagation_against/propagation_leaving_values (emit_contracts.nika) take the indexes emit_contracts_state already holds, the Rust host calls buffer_plans_indexed / propagation_against_indexed; check::host::Host borrows the walk's CheckWorld own_methods/library_methods so tethered always calls buffer_plans_indexed; walked/propagation take an optional own index (method_indexes builds only what it is not handed); sysroot hands the package's own index to a file lowered with its tests when its ledger has the package's functions and no more (no pausing test). keeps_infer and the tether sites not changed: the count shows keeps_infer once per package and tether unreached. Rust for #557/#125: borrowed parameters passed through (check/mod.rs walked, propagation, propagation_against_indexed, method_indexes; check/host.rs Host fields; emit/mod.rs ContractsHost impl) and one condition in sysroot.rs (own_keys: the file ledger's function count equals the package's).
Fixes: #4396
Tests: cold lower-std of HEAD vs working tree, both from a fresh copy and salt: diff -rq of the crates trees differs only in the changed sources, lowered/emit_contracts.rs and lowered.rs's LOWERED_DIGEST; method_index 1290 calls / 1888 ms -> 230 / 103 ms, on >=5k ledgers 361 / 1675 ms -> 13 / 62 ms (each site at most once per package); wall 110.9 -> 108.8 s; lower-std fixpoint clean; nikaia test --both-settings --filter _keep 266 passed 0 failed; cargo test --lib check:: emit:: sysroot:: 0+1+8 passed; cargo build fast, clippy -D warnings, cargo fmt and pre-push green
Gate: green
Deviation: keeps_infer does not take a KeepsIndexes and the tether sites are unchanged: per-site counts show keeps_infer builds once per package (2 calls on large ledgers) and tether.rs is not called by lower-std, so step 2's condition (more than a handful of calls on a large ledger) does not hold for them
Found: none
Needs: none
Changelog: Faster lowering: the emitter's keep plans and the check's tether step reuse the ledgers' method indexes (cold lower-std method_index 1290 calls/1.89 s -> 230/0.10 s)
Issue: wrong I7: the suspected sites keeps_infer and tether.rs were not the cost; per-site count put 1.34 s of 1.67 s (large ledgers) in the emitter host's buffer_plans (emit/mod.rs:1103, 288 calls on the 12k own ledger), the rest in the walk's None paths for files lowered with their tests
Friction: none
Disk freed: scratch copies deleted; target/nikaia-project-tests 2.2G, / 9.7G free (86% used), no new cache entry over 100 MB
Reviewed: 84887ce0553fda6b58f4195871479269aec9f363d67cf912194dc976445f13aa
Pushed: local 9da8c18b884155325fe0d953a4c34b7dbf2bcd4a
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDuAnAW4t6UTRVxPHB4
Supervisor: 2026-12-20: auto-accepted (Result/Deviation as written)
