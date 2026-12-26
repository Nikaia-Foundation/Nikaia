1. **Most cost:** my first version of the rule never fired. It accepted only view-typed bindings, or names that `a_name_that_is_lent` returns true for. A plain lent parameter keeps a non-view type in the checker and is lent only through `a_lent_parameter`. It took a full lower-std/build cycle to see that. A second cycle went on match-payload bindings, which are out of scope after the match, so they had to be collected from `pattern_names`.
2. **Looked up:** how `lent_reads` turns into `&` in `emit_expr_written`. Where the non-text `let` typing sits in `check_core_stmt.nika`. That `a_lent_parameter` lives in `check_fields.nika`. Whether rustc extends a temporary's lifetime through `if`/`match` arms of a `let`; I checked that with plain rustc. The brief could have named all four.
3. **Checks:**
   - Useful: the four issue probes on HEAD; the edge cases (`let mut`, owned local plus made, value pushed into a list) on the old and new binary; the `--both-settings` filters `arm`, `lent_` and `choice`; the fixpoint; clippy; pre-push.
   - Partly wasted: probes n2 and n5 (reusing `p` after the `let`). They only showed NK2105, which a plain `let got = p` draws too, so that is by design.
4. **One change:** the issue's *Locations* should name the emit path for lent values (`facts.lent_reads` → `emit_expr_written`), not only the checker function under suspicion.
5. **What the issue lacked:**
   - `wrong I7`, lightly: the suspected `lent_arms_bound`/`choice_of_views_and_text` handles only Text, so the fix belongs in a sibling rule for non-text types.
   - `knowledge: Lowering | a plain lent parameter keeps a non-view Ty in the checker; ask CheckState::a_lent_parameter, not the view flag.`
6. Fact: Lowering | To lend a value made in an arm, add its node to `facts.lent_reads`; the emitter writes `&expr`, and Rust's temporary lifetime extension keeps it alive through the `if`/`match` arms of a `let`.
   Fact: Core | `commit.nika` refuses files that are already staged, so after running pre-push on staged files, unstage them with `git restore --staged -- FILES`.
7. Fact: Ledger and bounds proofs | A checker change to `check_*.nika` re-keys a few lines of `nikaia.proofs` (a handful of entries dropped or added, 2026-12-21, commit 030976a4); commit them with the change.
