1. **What cost the most.** `nikaia fmt` on `prover_walk.nika` and `prover_scope.nika` rewrote dozens of hunks I had not touched (the closing-brace indent of multi-line conditions). I had to restore the HEAD text and put back only my own hunks, which cost a full extra build cycle. The second cost was the `type_rules.nika` cycle: `lower-std` ran for more than 10 minutes, so the foreground call was moved to the background.
2. **What I looked up.** Where the prover keeps names and facts (`scope.ints`, `scope.loose`, `rebind`, and `length_of` as the model for a flag under `name.`). How the D6 check in `type_rules.nika` builds `__el` and `sized_len_at_entry`. That `--bless-stderr` also writes a `.stderr` for tests that print only a rustc warning. The brief could have pointed to `length_of` as the pattern to follow.
3. **Checks run.** Old-binary probes p1–p4, which gave the fails-before evidence. Two fixpoint cycles. The filtered tests (`null`/`option`/`prover`/`sized`: 172 passed; `sized`: 12 passed). Clippy and `pre-push` twice. Wasted: one build cycle on a fact guard that could never pass (`mentions(fact, flag)` is always true), and the `--bless-stderr` run, whose four extra `.stderr` files I had to delete.
4. **One change.** builder.md should say that `nikaia fmt` is not stable on some committed compiler `.nika` files. A builder should diff after `fmt` and keep only their own hunks, or check `fmt` on a scratch copy.
5. **What the issue lacked.**
   - `knowledge: Lowering | proved asserts are dropped from the build, so a let that only they read draws rustc's "Unused variable" warning; name such generated bindings with a leading _.`
   - `knowledge: Core | a test with no .stderr does not check stderr, so a warning-free result is pinned by an empty .stderr file.`
   - Otherwise complete: the probe, the files and #3860 were all given.
6. Fact lines:
   - `Fact: Core | nikaia fmt on prover_walk.nika and prover_scope.nika rewrites untouched closing-brace indents; commit only your own hunks.`
   - `Fact: Core | --bless-stderr with a filter writes .stderr files for matched tests that only print a rustc warning; check git status afterwards.`
   - `Fact: Lowering | a change to type_rules.nika makes the cycle's first lower-std take more than 10 minutes (2026-12-15, before 4ef84958), so run it in the background.`
7. Facts for the work area (Ledger and bounds proofs):
   - `Fact: Ledger and bounds proofs | the prover reads optional-let null-ness through the 0/1 flag null_of(name) = "{name}.null" (prover_scope.nika); it is bound in prover_null_bound and prover_null_fact (prover_walk.nika) and read by null_compared (prove_terms.nika), 01b694a5, 2026-12-15.`
   - `Fact: Ledger and bounds proofs | parameters and let mut optionals carry no null flag on purpose, so reading one would add new preconditions (01b694a5, 2026-12-15).`
