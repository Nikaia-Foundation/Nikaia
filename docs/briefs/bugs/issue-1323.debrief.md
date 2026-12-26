1. **What cost the most:** the false refusals of handed-back values. Each new shape (`return l`, `l` as the block's value, a `return` inside one branch) cost a full lower-std and build cycle. I learned that a `return` records no taking in `handed` only after one cycle had passed with the probe still refused. The interrupted background cycle cost one more rerun.
2. **What I had to look up:** the real syntax of cleanups and of `sync` (`impl Cleanup for T`, `sync` after the signature), the argument order of `fs::write`, and that `Expr::Variable` carries a `Symbol` resolved with `world.words.resolve`. I also had to find NK2605's pending machinery (`cleanups_pending`, `closed_by_hand`) to defer the refusal.
3. **Checks:**
   - Run: probes on the old and new binaries, both new tests with `--both-settings`, the cleanup/sync/drop_/close/return filters, `it` cleanup_points/contracts/pausing_lambdas/racing (97 passed), the lower-std fixpoint, pre-push.
   - Wasted: one cycle on the `closed_by_hand` `until`/way-out tweak, which could never work because `return` takes nothing.
4. **One change that would save the most:** the probe matrix in builder.md should name "a value returned or yielded as a block's tail" as a standard case for any refusal about where a value dies.
5. **What the issue lacked:**
   - `broke I3`: the probe does not parse (`type`, `cleanup Res {}`, `sync fn`).
   - `wrong I7`: it said rustc refuses the `.await`; today the program builds and panics at runtime in `settle_after_sync`.
   - `rules-gap`: the issue did not say that a value handed back from the `sync` function must stay legal.
   - `knowledge: Core | A refusal about a value dying in a function must defer to the block's end (cleanups_pending), because a `return r` or a block-tail `r` hands it on, and neither records a taking in `handed`.`
6. **Traps for the next builder:**
   - `Fact: Lowering | In check code, `Expr::Variable(name, _)` holds a `Symbol`; turn it into a `String` with `world.words.resolve(name).clone()` before calling a helper that takes a `String`.`
   - `Fact: Core | `cycle.sh` piped through `tail` hides lower-std refusals, so a stale binary passes for a fresh one; check the lowered file mtimes or grep `^Error` first.`
