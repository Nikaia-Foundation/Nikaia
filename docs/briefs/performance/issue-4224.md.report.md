Result: done
Files: crates/nikaia/src/bounds.rs crates/nikaia/src/contracts/panics.rs crates/nikaia-compiler/src/bounds_proven.nika crates/nikaia-compiler/src/lowered/bounds_proven.rs crates/nikaia-compiler/src/lowered.rs
Commit: Bounds questions hash the package's ledger once per proof, not once per unit
Body: `ledger_hashes` now hashes each function apart (`function_hashed`, the same Debug text as before) and sums the hashes (wrapping, per salt); `panics::infer` works out the package ledger's per-function hashes and sum once (`bounds::LedgerHashed::of(own)`, lazily in a OnceLock) and hands them to `bounds::found` and `bounds::proven_for_lowering`; a unit's question then adds only its `published_only` layer's functions and takes off `own`'s for the same keys. The merged layers [published, own] still hash equal to the lowering's single ledger (a sum over the same first-wins set), so the lowering still takes the ledger's proof (emit time unchanged). Key values change once: kept walks (`~/.cache/nikaia/walks`) under the old keys only miss and nothing kept can now claim what is not so, and the book is not keyed by them, so WALK_VERSION's y is raised (8.3 -> 8.4, pre-push `walk-version`), not x. Rust touched (existing host plumbing, for #557 / #125): bounds.rs `ledger_hashes`, `asked_of`, `walk_key`, `found`, `proven_for_lowering` (a `known` parameter), new `LedgerHashed`, `first_of_each` and `function_hashed` split out of `ledger_hashes`; panics.rs passes the hashes. The hasher stays host plumbing (ADR-platform-layer-v1): no decision moved, nothing that can be Nikaia added.
Fixes: #4224
Tests: cold `lower-std --sysroot` on two `git archive HEAD` copies (e41abef4d), NIKAIA_LOWER_TIMES=1, fresh salt, 4 cores: compiler package (286 files) ledger panics 25.193 s -> 21.880 s, ledger 73.873 s -> 63.864 s; logic panics 18.263 s -> 17.143 s; `diff -r` of the two copies' `crates/` after lower-std empty (lowered files byte-identical); clippy -D warnings clean; `nikaia test --project tests/compiler --filter bound --filter prove --filter panic --filter ledger` 390 passed; the whole `tests/compiler` once with the new binary 3851 passed, 3 failed, the failing program shown being `project_fresh_roots` (Cargo started 2, expected 1), which fails on $NIKAIA_OLD (e41abef4d) too, so red on develop; pre-push expectations, area-tests (bounds_ prover_), walk-version green
Gate: green
Deviation: none
Found: a cold `lower-std --sysroot` of a `git archive` copy of e41abef4d ("Merge branch 'develop'..."), run with that commit's own binary $NIKAIA_OLD (NIKAIA_LOWER_TIMES=1, fresh NIKAIA_LOWER_CACHE_SALT), does not reproduce the committed crates/nikaia-compiler/src/lowered/logic/lowered/sv_simplex.rs: at line 1720 it writes `nikaia_std::index::at(*(&self.level_vars[nikaia_std::index::at(level)])..)` where HEAD has the proven `unsafe { nikaia_std::proven::read(&self.level_vars, (level) as usize) }`, so one proof is lost on a cold run (the in-tree lower-std writes the same); expected: a lower-std of HEAD leaves the lowered files as committed (CLAUDE.md, lowered files are lower-std's output); cause unknown, suspected the run-to-run split of book answers in packages/logic/nikaia.proofs (`proofs_ask_as`)
Needs: none
Changelog: none
Issue: complete
Friction: none
Disk freed: 341M scratch (two HEAD copies); target/nikaia-project-tests 3.1G, / 21G free; new entries over 100 MB: rust-library-splice/c4e6b857... 893M, rust-library-user/c4e6b857... 957M (full tests/compiler run)
Reviewed: f406d0e6e5104fa55c5ea46941c2f5d10b74575f509efb9d5d0cf2b1f762bcb0
Pushed: local 0539da708d4dba9bed0189a4e7fee781cb61b3e6
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
