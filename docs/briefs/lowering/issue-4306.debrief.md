1. **Most cost:** proving that the change found the same and counted fewer walks. I needed three debug builds (forced walk with compare, count, miss reasons), and each took a cold `lower-std` of about 190 s on a copy of HEAD. Wall-time A/B was ±10 s of noise under load, so it was wasted.
2. **Looked up:**
   - `walk-version` in pre-push needs a raise of `WALK_VERSION` (bounds_proven.nika:50, x/y rule).
   - `found_read`/`found_asked` only ever grow (checked by grep).
   - A cold run needs `NIKAIA_LOWER_CACHE_SALT` plus `--sysroot` on a `git archive` copy.
   - `nikaia test` takes `--filter` more than once.
3. **Checks:**
   - Useful: the soundness compare (8,452 hits, 0 differences), the byte-identical cold `lower-std`, the book convergence (three runs), the 188 bounds tests and pre-push.
   - Wasted: the interleaved wall-time A/B, and re-running 5 failing tests on the old binary (they were already red on HEAD).
4. **Change that would save the most:** the brief should say "a change to bounds_walk.nika raises `WALK_VERSION` (y if it proves the same)". It should also list which tests and which pre-push checks are already red on HEAD.
5. **What the issue lacked:**
   - `wrong I5`: the issue said 39,744 walks could be saved. It counted every re-walk that found the same, but most of those read an entry that had changed. Only about 14,300 are provably unread.
   - `rules-gap`: the issue did not say that `nikaia.proofs` churns when fewer walks run, which is cache churn, not a change in output.
   - `knowledge: Ledger and bounds proofs | a change to the walk's files needs a WALK_VERSION raise, checked by pre-push walk-version`.
6. **Traps:**
   - Fact: Ledger and bounds proofs | Changing bounds_walk.nika or bounds_rules.nika makes pre-push `walk-version` red until `WALK_VERSION` in bounds_proven.nika is raised (y when the walk proves the same, x in doubt).
   - Fact: Ledger and bounds proofs | Fewer walks rewrite both `nikaia.proofs` books (questions and traces), which converge after 2 cold runs; the lowered `.rs` stays identical, so commit the converged book.
   - Fact: Core | At 282285f9a, pre-push `expectations` is red (let_moved_read_again, a_moving_field_taken_out_of_a_parameter_still_keeps_it), and 3 bounds tests fail on HEAD's binary (a_book_that_lost_a_long_certificate…, a_cached_lowering_is_lowered_again…, a_rejected_loop_guess_leaves_no_entry).
7. **For the next builder in this area:**
   - Fact: Ledger and bounds proofs | The returns memo is `bounding_returns_round` in crates/nikaia-compiler/src/bounds_walk.nika (`ReturnsWalked`/`ReturnsMeasured`, keyed via `rules_reads_kept` in bounds_rules.nika).
   - Fact: Ledger and bounds proofs | Measure walks with a debug build counting walks per memo branch, cold `lower-std` (fresh `NIKAIA_LOWER_CACHE_SALT`, `--sysroot` on a `git archive` copy), about 190 s; wall time is noise (±10 s), so count instead.
   - Fact: Ledger and bounds proofs | 2026-12-20, 7c2b4ffe: walks from bounds_returns 260,361 → 246,043; the walked memo's misses are 893 calls (36,485 walks) on a changed read entry with the same findings, and 995 calls (about 8,300 walks) on whole-`asked` mismatches (`bounding_returns_asked`).
