Result: done
Files: crates/nikaia/src/bounds.rs crates/nikaia/src/contracts/panics.rs crates/nikaia-compiler/src/bounds_proven.nika crates/nikaia-compiler/src/lowered/bounds_proven.rs crates/nikaia-compiler/src/lowered.rs
Commit: Bounds questions hash the package's ledger once per proof, not once per unit
Body: `ledger_hashes` now hashes each function of the read-as-one layers apart and sums the hashes (wrapping, per salt), so the sum does not depend on how functions split into layers: `[published, own]` (ledger pass) still equals the lowering's one merged ledger (`proven_taken`, #4174). `panics::infer` works out `own`'s sum once (`bounds::Hashed::of`, lazily in a OnceLock) and hands it to `found` and `proven_for_lowering`; a question then hashes only the unit's published functions and subtracts the `own` entries they shadow. `Hashed` borrows the ledger, so it is no address-keyed cache. WALK_VERSION raised 8.3 -> 8.4 (y, pre-push's walk-version guard asks one for a change to bounds.rs): only user-cache walk keys change value, old entries just miss and none can hold what is not so, so not x; the book (`nikaia.proofs`) holds no such key. Rust touched (for #557 / #125, host plumbing of the hasher, ADR-platform-layer-v1): bounds.rs `asked_of`, `walk_key`, `ledger_hashes`, new `Hashed`, `ledger_sums`, `added`, `function_hashes`; panics.rs `infer` (two arguments). Measured cold `lower-std` (NIKAIA_LOWER_TIMES=1, fresh salt and XDG cache, `--sysroot` on `git archive HEAD` copies, 4 cores, back to back, 2026-12-20 at 8bd387f62): compiler package `ledger panics` 28.187 s -> 25.068 s (-11 %), ledger 71.257 s -> 68.856 s, files 39.390 s -> 39.037 s (lowering still takes the kept proofs); logic package panics 19.676 s -> 20.587 s (noise, few units); wall 168.5 s -> 167.1 s.
Fixes: #4224
Tests: `diff -r` of the lowered/ and nikaia-std/src of the two cold copies (old binary vs new) is empty; the 185 files `grep -l "bounds\|proven" tests/compiler/tests/*.nika` names (188 programs) with --both-settings: 187 pass, a_rejected_loop_guess_leaves_no_entry fails ("second build ... asked only what the book keeps: false") on $NIKAIA_OLD as well, red on develop; cargo test -p nikaia --lib bounds:: and contracts:: green; pre-push expectations 974/975, the one red the lowered-digest test of the staged tree digest (it covers the sv_simplex line below), which commit.nika rewrites to the committed set's; cargo clippy -p nikaia -D warnings clean, cargo fmt. The shared tree's `lower-std` changed sv_simplex.rs line 1720 (an index proof lost) and lowered.rs digests, but the old binary's cold run on a HEAD copy gives the same line: not this change, not committed (packages/logic/nikaia.proofs was already modified by another agent).
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Bounds proofs no longer hash a package's whole ledger once per file: the package's ledger is hashed once per proof (panics phase of a cold lower-std's compiler package 28.2 s -> 25.1 s).
Issue: complete
Friction: none
Disk freed: 2.0G (scratch copies target/scratch-4224); target/nikaia-project-tests 843M, / 38G free; no new cache entry over 100 MB
Reviewed: d24766814b85356cd9a04a1ab6d36d87dcad3ff5ceb2346610c1886736f0af17
Pushed: local 171d1ce13c9fdd7f91f38cb8a87ab08173f5f72c
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDuAnAW4t6UTRVxPHB4
