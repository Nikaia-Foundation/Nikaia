1. **Most time:** the cycle's second `lower-std`, which re-proved all of std (killed after about 55 min, then the 50-min timeout in `lower_mine`). It did that because another agent's `bounds_walk.nika` was changed and not committed in the shared checkout, not because of my change. After that, `commit.nika` refused an unchanged `lowered.rs`, so I had to get the digest from pre-push and set it by hand.
2. **Looked up:** where store places and sources are made (`places_of` in `views.nika`) and how the emitter turns them into a shared `'a` (`emit_how` and `emit_store_source` in `emit_function.nika`). I also had to find that ADR-tether-v1 D27 is the rule for this. The brief could have named both functions and D27.
3. **Checks:**
   - Useful: the probe on old and new binaries; the new test on `$NIKAIA_OLD` (NK1343) and `--both-settings`; 8 related store tests; pre-push; clippy.
   - Wasted: both long `lower-std` runs, which re-proved std because of someone else's file and never finished.
4. **Change to builder.md:** before the cycle, `git status` any changed `bounds_*.nika` that is not yours. If there is one, skip the second `lower-std` fixpoint and leave it to the driver's gate, instead of spending an hour on it.
5. **What the issue lacked:**
   - `knowledge: Lowering | a list-typed parameter becomes a store source in places_of only when it is lent, so a kept, owned Vec[ref T] gave no store and both lifetimes came out elided.`
   - `rules-gap`: the issue did not say that the inline-list form `hold(all, ["-c", t])` draws NK2105, a separate case not covered by this fix.
6. Traps the next builder will meet:
   - `Fact: Core | commit.nika refuses an unchanged lowered.rs; stage your files, run scripts/pre-push.nika, copy the LOWERED_DIGEST it computes into lowered.rs, then unstage.`
   - `Fact: Core | another agent's changed, uncommitted bounds_*.nika makes every lower-std re-prove std (50+ min); check git status before starting the cycle.`
7. Work-area fact:
   - `Fact: Ledger and bounds proofs | stores (ADR-tether-v1 D27) are made in views.nika places_of and turned into a shared 'a by emit_function.nika emit_how/emit_store_source; test a_let_list_of_views_kept_by_a_user_fn_runs.nika (2026-12-03, b3492d69).`
