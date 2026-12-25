Result: done
Files: crates/nikaia-compiler/src/check_calls.nika crates/nikaia-compiler/src/check_state.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_calls.rs crates/nikaia-compiler/src/lowered/check_state.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia/src/check/mod.rs
Commit: check: index each callee's declaration once per file, not a text walk per call
Body: `check_callees` (check_calls.nika) indexes every free fn (`size`) and impl method (`Shelf::size`) of `here`, then `beside` in order, first declaration wins, with whether its generics carry a bound (`CheckCallee` in `CheckWorld.callees`); `bindings_read_off_impls` is now a map lookup, skipping `read_off_bounds` for an unbounded or undeclared callee; `read_off_impls_in` is gone. Rust added for #557/#125: three lines in crates/nikaia/src/check/mod.rs `walked` that call `check_callees` and set the new field (the CheckWorld literal is Rust).
Fixes: #4452
Tests: 21 generic-trait/associated-type tests (ADR-generic-traits-v1 D4-D6, ADR-associated-types-v1 D3-D4) pass unchanged; cold lower-std on HEAD vs this tree: only check_calls/check_state lowered, lowered.rs and nikaia.proofs entries of the changed fns differ, no ledger differs; lower-std fixpoint holds; clippy, cargo fmt, pre-push (expectations 974) green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: The checker looks up a call's callee in an index made once per file instead of walking every file's items by text for each call (cold lower-std, compiler: ledger check_units 11.5 s -> 6.7 s, check 43.1 s -> 35.9 s summed).
Issue: complete
Comment: #3399 #4452 measured, cold lower-std (NIKAIA_LOWER_TIMES=1, fresh salt, --sysroot copy), compiler package, 2026-12-20: before at dbd1bb9a7 ledger check_units 11.487 s, check 43.112 s summed, ledger 47.861 s; after ledger check_units 6.679 s, check 35.903 s, ledger 42.796 s. gdb samples (90 rounds): read_off_impls_in 0, lookup 1 of 61 check_walked_walk threads; the per-file index build index_callees is 5 of 68 check::walked threads (it reads all files' items once per file, N^2 over files); a package-wide index would remove it but needs the Rust callers to map units to each file's beside order.
Friction: none
Disk freed: scratch copies (head, after, gdb samples) deleted; target/nikaia-project-tests 2.2G, / 11G free of 252G, no new cache entry over 100 MB
Reviewed: a12b1e4a7a291ccbcabf155a39bdb57359abeca184a095042a2dfe38c43d8b0e
Pushed: local 237f26c48c46a5aadb7bb9f3e8df1d6686664553
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDuAnAW4t6UTRVxPHB4
