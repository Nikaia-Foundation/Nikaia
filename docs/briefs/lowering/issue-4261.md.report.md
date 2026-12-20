Result: done
Files: crates/nikaia/src/sysroot.rs
Commit: lower-std: hand a toolchain package's ledger to the dependents that read it as lowered elsewhere
Body: `lower_std` dropped the ledger `lower_package` returned for a toolchain package, and `lowered_elsewhere_ledger` filled its `lowered-elsewhere-ledger-v1` entry only on its own miss, so `crates/nikaia` inferred the compiler package's whole ledger a second time on every cold run or changed compiler package. Now `lower_std` stores the ledger under that key, built from the same `tools_inputs` (after the book is written, the inputs the lookup computes), through a new `keep_lowered_elsewhere_ledger` shared with the miss path. Same inputs on both sides: `ToolsManifest::of` of the same directory, `tools_sources` of the same directory, the same `nikaia.proofs`, `tools_build()` (crates/nikaia is lowered at `tools_build()` and hands it on), threads `None`. `writes` changes only the book records and the `package-ledger-v2` reuse, not inference; the book read in pass 2 is the one pass 1 wrote, whose answers are the ones pass 1 used. Rust touched, for #557 / #125: `lower_std` keeps the ledger and stores it (6 lines), the store moved out of `lowered_elsewhere_ledger` into `keep_lowered_elsewhere_ledger` (existing host plumbing, no decision in it).
Fixes: #4261
Tests: cold `NIKAIA_LOWER_TIMES=1 lower-std --sysroot` on a `git archive` copy of 215046c17 with a fresh salt, 4 cores, 2026-12-20: before ($NIKAIA_OLD) 221.2 s wall, compiler ledger 70.6 s plus 69.5 s again; after 147.0 s, compiler ledger once (72.2 s); `diff -r` of both runs' `crates/` against HEAD's copy is empty (lowered files, ledgers and books byte-identical); `cargo test --lib sysroot::` 8 passed; fmt and clippy clean; pre-push expectations 974 passed, 2 failed (a_moving_field_taken_out_of_a_parameter_still_keeps_it, let_moved_read_again), both also fail on $NIKAIA_OLD (already red on develop)
Gate: green
Deviation: none
Found: cold lower-std cost (215046c17 plus this fix, 2026-12-20, NIKAIA_LOWER_TIMES=1, 4 cores): the ledger's `panics` walk takes 26.5 s of the compiler package's 72.2 s ledger and 19.9 s of the logic package's 22.3 s ledger (the issue's next measurement); cause unknown, suspected bounding_block / prove_rounds in the panics pass
Found: cold lower-std cost (215046c17 plus this fix, 2026-12-20, NIKAIA_LOWER_TIMES=1, 4 cores): the compiler package's `files` phase (check and emit of 286 files, wall clock) takes 40.9 s of the 147.0 s run; cause unknown, not traced to one function
Needs: none
Changelog: lower-std infers the compiler package's ledger once: a cold run no longer lowers it again as crates/nikaia's dependency (221 s to 147 s on 4 cores)
Issue: complete
Friction: none
Disk freed: scratch run copies removed; target/nikaia-project-tests 1.6G, / 29G free, no new cache entry over 100 MB
Reviewed: e35be60f74f9f00fa4ceaf9ab8d85a11eba4aabdfa1e5c981e4f57feae9470eb
Pushed: local 3b2c6f05098a7d4776720c1b443f28387e8ff633
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDuAnAW4t6UTRVxPHB4
