Result: done
Files: crates/nikaia-compiler/src/prove_run.nika crates/nikaia-compiler/src/lowered/prove_run.rs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia/src/contracts/panics.rs crates/nikaia/src/bounds.rs crates/nikaia-compiler/src/bounds_proven.nika crates/nikaia-compiler/src/lowered/bounds_proven.rs
Commit: A unit is proved with only its published contracts before the package's ledger, not a copy of the ledger
Body: `prove_run::published_only` returns only the functions a unit published of (one shared `published_into` with `prove_with_published`); `panics::infer` hands `[&touched, own, library]` to both `proven_for_lowering` and the `found` walks (a second per-unit copy the issue did not name). `bounds.rs` `asked_of`/`ledger_hashes` now hash the ledgers before the last as one overlay (first layer with the key wins), so the question equals the lowering's `[published, std]` one and `proven_taken` still takes the panics proof; for lists of one or two ledgers the hashed text is unchanged. Readers checked: `bm_ensured`, `bm_collected`, `bm_required`, `bm_each` first-wins; `bm_changing_params` (OR-join) and `bm_changing_methods` (set) read signatures, idempotent; `bm_free_functions` is last-wins, same signatures so same table; `text_twins_alike` (bounds.rs) asks whether any ledger before the last names text, touched is a subset of own, unchanged. `WALK_VERSION` 7.1 -> 7.2 (y: kept walks still hold, the hashed question is unchanged for one or two ledgers).
Fixes: #4174
Tests: 17 tests naming ensures/requires pass (`nikaia test --both-settings --filter`); clippy clean; `cargo test --lib bounds:: / contracts::` ok; lowered files: an uncached `lower-std` of HEAD+prove_run.nika by the old and the new binary gives byte-identical `crates/` (lowered/ and nikaia.proofs, 0 diff lines); vs HEAD only prove_run.rs, lowered.rs digest and 3 book entries of the re-proved prove_run.nika change. Measured (this machine, 4 cores, cold `NIKAIA_LOWER_TIMES=1 lower-std --sysroot` on git-archive copies, 2026-12-19): compiler package `panics` 33.301 s at HEAD ec9a47d5d and 34.465 s old binary on the changed source, 29.394 s new binary (ledger 74.380 / 76.296 -> 70.757 s); std's package `panics` 33.331 / 35.627 -> 31.682 s. pre-push all green (walk-version, area-tests bounds_ prover_, expectations 965).
Gate: green
Deviation: `crates/nikaia/src/bounds.rs` changed too (not in the issue's Changes): without the overlay hash the lowering's `proven_taken` question no longer matched and every unit was proved again; a first build without it also changed 2554 book questions because the `found` walks' list lacked `own`.
Found: none
Needs: none
Changelog: Proving a package no longer copies its whole ledger once per proved file: a unit's published contracts go in a small ledger read before the package's.
Issue: broke I4a: the `found` walks in `panics::infer` also call `published_of` and the lowering's `proven_taken` compares a question hashed per ledger, so the list change needed both, which the issue's reader check (bm_* only) did not cover
Owner: none
Comment: none
Friction: none
Disk freed: 437M (scratch copies /tmp/sp/issue-4174); target/nikaia-project-tests 599M, / 45G free of 252G, no new cache entry over 100 MB
Reviewed: e0841535dbc428f27be513bc80a6bad4d54d9dccc8150fd21c8708a9cdda3fa6
Pushed: local 0ff8403fe1f0c844058da73b164906025ed73e60
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDuAnAW4t6UTRVxPHB4
Supervisor: 2026-12-19: auto-accepted (Result/Deviation as written)
