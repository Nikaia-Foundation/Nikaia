1. **Most time:** waiting on whole-package runs. I ran `lower-std --bounds --asserts` twice (5 min each) to get the per-file site list. One `nikaia check FILE` on `wait_order.nika` hit its 10-minute background limit and was stopped, because it checks the whole package.
2. **Looked up:**
   - how the driver's figure is made: `drive.nika`, then `scripts/proved.nika`;
   - that `proved.nika` refuses a report path outside the checkout;
   - that only `crates/nikaia-compiler` counts, not `runtime/`;
   - that the per-site reasons live in the `--bounds` report under `bounds in …/F.nika`.
3. **Checks:** two `--bounds` runs (both needed), the build cycle, one fixpoint `lower-std`, 35 filtered tests, `pre-push`. The two `nikaia check` runs were wasted: lower-std would have shown the NK1350 warnings anyway, and the second run was killed.
4. **Biggest saver:** the brief should name the measuring command and its scope: "`lower-std --bounds --asserts > target/X`, then `proved.nika -- target/X`; the report must sit under the checkout; only the compiler package counts".
5. **Issue judged:**
   - `wrong I7`: the issue said the figure was still down. At HEAD 530c3aa0b, before my change, it was already back at 81.64 %, and the second commit's `runtime/` files are not counted at all.
   - `broke I5`: the issue had no per-file site list from the `--bounds` report.
   - `knowledge: Ledger and bounds proofs | proved.nika counts only crates/nikaia-compiler; std runtime/ proofs never enter the driver's PROVED figure.`
6. Traps for the next builder:
   - `Fact: Ledger and bounds proofs | scripts/proved.nika refuses a report path outside the working directory; write the --bounds report under target/.`
   - `Fact: Ledger and bounds proofs | nikaia check FILE on a crates/nikaia-compiler file checks the whole package and outran a 10-minute background limit (2026-12-15); use lower-std's output for its warnings instead.`
   - `Fact: Ledger and bounds proofs | A Span copies by itself: `.clone()` on one draws an NK1350 warning.`
7. For the next builder in this area:
   - `Fact: Ledger and bounds proofs | Measure: target/fast/nikaia lower-std --bounds --asserts > target/X/R (about 5 min wall, 2026-12-15), then nikaia run scripts/proved.nika -- target/X/R; per-file sites follow the "bounds in …/F.nika" line.`
   - `Fact: Ledger and bounds proofs | Package figure 4363/5344 indexes (81.64 %), 2300 left at 530c3aa0b; 4362/5323 (81.95 %), 2279 left after cd87a352 (2026-12-15).`
   - `Fact: Ledger and bounds proofs | An index by an id stored in another list (walk.ends[id], id from a binding list) stays unproved (D4/D8); carry the data itself or merge parallel lists into one list of structs. That took wait_order.nika from 25 unproved indexes to 5 (cd87a352).`
