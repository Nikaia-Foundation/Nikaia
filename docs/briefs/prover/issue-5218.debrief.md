1. **Most cost:** waiting on long checks. A full `lower-std`/build cycle took 9–13 min and I ran it twice. `pre-push` took about 15 min. Another session's `lower-std` with an older binary overwrote my lowered files, which cost a second round of about 40 min. Before the first edit, a long read of `bounds_walk.nika` used up one whole context.
2. **Looked up:** where `pinned_in` drops facts, how `match` arm numbers reach the walk (`whole_arms`), which rules keep a lambda's captures unchanged (NK2305, NK2101, rustc's borrow), and when `WALK_VERSION` takes `x` or `y`.
3. **Checks:** warnings, `lower-std` and its fixpoint, touched tests at both settings, `it`, clippy, `unproved`, `ledgers`, `pre-push`. Wasted: the first clippy (it ran in the overwrite window), `ledgers --check` (the driver refreshes those), and overlapping test filters (`prove`, `proved`, `derived`). I piped the first warnings run through `tail`, so I never saw whether it was red.
4. **One change:** `builder.md` should say to run `pre-push --only expectations` right after the fixpoint. It found `check_walk_proofs` only at the end.
5. **Issue lacked:**
   - `wrong I7`: the walk never entered the lambda, and names it hands on were pinned as well; the issue named only missing facts at the call.
   - `knowledge: Ledger and bounds proofs | A lambda cannot see a captured name changed by others, so facts where it is made hold whenever it runs.`
6. **Traps:**
   - `Fact: Core | A "settings disagree" failure on a rustc visibility warning can come from the shared test cache: rerun it, also with HEAD's binary, before blaming your change.`
   - `Fact: Lowering | In a parameter, a String that is put into a tuple counts as kept, so passing a view draws NK1102: take ref String.`
   - `Fact: Core | A match arm cannot be a bare for, and "over ?? return {" does not parse before a block: use a block arm, or match null first.`
7. **Same area next:**
   - `Fact: Ledger and bounds proofs | Lambdas are walked by bounding_lambda in bounds_walk.nika; item facts shared with for are in bounding_list_item and bounding_range_item (4d6b4295, 2026-12-26).`
   - `Fact: Ledger and bounds proofs | nikaia run scripts/unproved.nika -- --check gives index 835, overflow 895, division 3 for the compiler (4d6b4295, 2026-12-26).`
   - `Fact: Ledger and bounds proofs | for (i, x) in held.iter().enumerate() does not prove a callee's held[i], and neither does the lambda form (probed on eaddd362ad and on this change's build, 2026-12-26).`
