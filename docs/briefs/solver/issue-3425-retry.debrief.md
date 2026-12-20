1. **Most turns:** reading the prover to see how `mut self` fields, method-call throws (`may_throw` treats every method call as maybe-throwing) and length tracking work, about 25 turns. After that came three build cycles of 7–9 minutes each. One cycle was lost to `throws` used as a parameter name. Another was lost to a let-bound lambda that rustc refused.
2. **Looked up:**
   - The #3574 decision text (via `gh api`), which says "before each call".
   - ADR-369 D2.
   - How `"rule of the type"` is matched in the checker, prover and `--asserts`.
   - That `method_callees` holds std keys such as `Vec::push`.
   - That `length_stays` is path-aware while `changes_length_in` is not.

   The brief could have named `prover_walk.nika`'s entry block for receivers, `check_core_leaves.nika:1452` and `check_facts.nika check_claim_point`.
3. **Checks:** run, check, `--bounds` and `--asserts` probes; the filtered tests; the fails-before run on `$NIKAIA_OLD`; pre-push; clippy. The wasted ones were the build in cycle 1 (the source did not lower) and the two small lambda probes, which did not reproduce the failure.
4. **One change:** builder.md should say that a reserved word as an identifier and a let-bound lambda passed to a `fn(ref T)` parameter are refusals to look for in `.nika` before the first cycle.
5. **What the issue lacked:**
   - `wrong I7`: "prover_throws already says whether a call can throw" holds only for calls by name. Every method call (`push`, `pop`) counts as maybe-throwing there, so "none before push" needed a new method-aware check.
   - `broke I5`: the Expected implies the Ring program runs with checks, but the default `unproved-claims` refuses it with NK1300. It runs only under `warn`, and the check before `fail(n)` then fires on every call (the list holds 3 slots there).
   - `rules-gap`: nothing asks an issue to say which settings its expected output assumes.
   - `knowledge: Probes | the prover forgets a list's length after pop/push, even on a let mut local`.
6. Traps for the next builder:
   - `Fact: Core | A parameter named throws (a reserved word) stops lower-std; name it can_fail.`
   - `Fact: Probes | changes_length_in/variable_text match only plain variables, so use length_stays/elements_stay (path-aware) for self.f paths.`
   - `Fact: Core | A let-bound lambda passed to a fn(ref Expr) -> bool parameter in several match arms lowered to an untyped |e| closure that rustc refused ("FnMut is not general enough", 2026-12-12); pass it inline.`
7. For the next builder in the Ledger and bounds proofs area:
   - `Fact: Ledger and bounds proofs | Rule asserts are written in type_rules.nika tr_rewrite_body; given ones are read in prover_walk.nika prover_expr_stmt, and the "rule before a call" ones are dropped in prover_block (92183315, 2026-12-12).`
   - `Fact: Ledger and bounds proofs | check --asserts on the Ring probe at 92183315 (2026-12-12): checks refused at fail(n) and at the method's end, the ones before pop/push dropped, last's self.slots[3] proved.`
