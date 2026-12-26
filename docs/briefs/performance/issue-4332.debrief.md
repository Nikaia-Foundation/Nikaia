1. **Most time:** the build cycles. I ran three re-proving `lower-std` passes, plus pre-push twice. The second pre-push was needed only because the `walk-version` check went red after I had already finished the build. The code change itself took few turns.
2. **Looked up:** the `walk-version` rule in `scripts/pre-push.nika` and the meaning of `WALK_VERSION` x.y in `bounds_proven.nika`. I also searched for how #4306 counted its 246,043 walks; its commit 7c2b4ffea is not on `develop`.
3. **Checks run:** the instrumented cold `lower-std` (needed: it gave the 12,180 → 12,150 figure); the final cold `lower-std` with the lowered diff and fixpoint check; the 199 bounds tests; clippy on `nikaia-compiler`; pre-push twice. Wasted: the first pre-push, and the separate fixpoint `lower-std` I started by hand when the cycle had already covered it.
4. **One change to save the most:** the brief should say "a change to a `bounds_*` file raises `WALK_VERSION`" without the condition "if the proofs books change". That rule is unconditional in pre-push, and knowing it would have saved one cycle and one pre-push.
5. **What the issue lacked:**
   - `wrong I7`: the issue says 995 re-walks have unchanged goals. Measured at 79eb07207, only 30 of the old key's 12,180 memo misses do. #4306 counted re-walks that find the same result, and most of those had changed goals.
   - `broke I5`: the target figure 246,043 comes from a commit not on `develop`, and the issue gives no command to reproduce it.
   - `wrong I7`: "`WALK_VERSION` raised if the proofs books change". Pre-push requires the raise for any change to a walk file.
6. Facts:
   - Fact: Ledger and bounds proofs | pre-push's `walk-version` is red for any staged `bounds_*`/`prove*` file unless `WALK_VERSION` in `bounds_proven.nika` is raised (`y` when kept walks still hold), and that raise re-proves std in one more cycle.
   - Fact: Measuring | One cold, instrumented `lower-std` counts a memo change before and after: print `eprintln("TAG miss") catch {}` at each miss and a second tag where only the old key would have missed, run with `NIKAIA_LOWER_CACHE_SALT=<new>`, and `grep -c` the log.
7. Facts for this work area:
   - Fact: Ledger and bounds proofs | The returns memo is `walked`/`measured` in `bounding_returns_round` (`crates/nikaia-compiler/src/bounds_walk.nika`, about line 18560); its key is now `ReturnsGoals` (commit 9fd5bb6c).
   - Fact: Ledger and bounds proofs | Cold `lower-std` at 79eb07207 plus 9fd5bb6c, 2026-12-21: 12,150 `bounds_rounds_settled` walks from `bounding_returns_round` (12,180 with the old key); what is left is #4331's case.
