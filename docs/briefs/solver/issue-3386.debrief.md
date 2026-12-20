1. **Most turns:** reading the rule framework and the walk's fact model before writing any code. That meant `rules_candidates`, `rules_at_call`, the branch join, the D2 forgetting, and the order of `rules_loop_entry`. Second was the cause hunt. `--bounds-trace` shows only the normal walk, so finding why a found rule failed took debug prints in the lowered Rust and three rebuilds.
2. **Looked up (the brief could have handed these over):**
   - Rule checks and the derived pass run in an order: derived preconditions settle callers first, and the rules are re-settled as they arrive (`bounds_proven.nika`).
   - The walk state is one per walk, shared by every branch; only the facts belong to a branch.
   - `bounding_push` splits a conjunction into its parts.
   - The `if` join keeps any fact the other arm proves, so a trivially true marker survives.
3. **Checks:**
   - Run: lower-std (re-proving, about 10 minutes, twice), `check --asserts` on the test, `check --bounds` on logic before and after, 100 filtered tests, the fails-before run, pre-push.
   - Wasted: one `--bounds-trace` run, which cannot see the rule-checking walks.
4. **One change:** builder.md should say that `check --asserts FILE` prints why each found rule failed ("`m` does not keep it"). It should also say that debugging a rule-checking walk means temporary prints in the lowered `.rs`, rebuilt without lower-std.
5. **What the issue lacked:**
   - `rules-gap`: it did not say that D8 and D7 interact with D11's callers-first order. `heap_up`'s claim depends on `bump`, which is walked before the rule can hold. The derived answers only ever shrink (`derived_note` keeps the intersection).
   - `knowledge: Prover | a D7 element claim at a callee's entry was not tied to its read xs[][v], so a fact like self.place[v] < 0 proved nothing about the read.` (Fixed in this run.)
6. Traps:
   - `Fact: Prover | Walk state lives in facts per branch, but BoundsWalk is shared across branches, and the if-join keeps a fact the other arm proves, so a marker fact must be falsifiable and read the lists to die with their changes.`
   - `Fact: Prover | --bounds-trace shows only the normal walk; why a found rule fails shows in check --asserts ("m does not keep it"), and the goals inside the rule check need temporary eprintln! lines in the lowered rules_*.rs.`
   - `Fact: Core | A report heredoc must be quoted (<<'EOF'); a backticked method name in a Comment line ran as a command and vanished from the report.`
7. Next builder in this area:
   - `Fact: Ledger and bounds proofs | The pair rule lives in bounds_rules.nika (rules_pair_*); its hooks are in bounds_walk.nika (bounding_stmt Let/Assign, bounding_expr Index, bounding_method_call, the if-join) and in the rules_loop_* and rules_exit functions.`
   - `Fact: Ledger and bounds proofs | check --bounds packages/logic/src/main.nika took 1m20 wall time at 3b6830a7c and 2m35 at 623ec91c (one run each, not counted); the D6 1.2x gate still needs a callgrind count.`
   - `Fact: Ledger and bounds proofs | At 623ec91c, check --asserts packages/logic/src/main.nika reports SvSat's pair rule as "bump_var does not keep it" (2026-12-07).`
