1. **What cost the most turns:** following value names through `prover_walk.nika` took the most turns. A write, a field, a `let mut`, a call that may change something and a `self.` path are each handled at a separate site, and every one of them needed its own branch that forgets the name or rebinds it. After that came three full lowering cycles. The third was forced by `WALK_VERSION`, which lives in a `bounds_*` file, so `lower-std` re-proved std.
2. **What I looked up that the brief could have handed me:**
   - How `claim_term`, `scope.ints` and the `pinned` closure fit together.
   - Where refutation values are printed: `prover_state` `refuted_values`, built by `shown` in `prove_text.nika`.
   - That `pre-push` demands a `WALK_VERSION` raise whenever the walk's files change.
   - That `nikaia check --asserts` takes a file, not a package directory.
3. **Checks:**
   - Useful: the three tests run on the old binary, the `lower-std` fixpoint, the targeted `--both-settings` runs, the census, clippy and pre-push.
   - Wasted:
     - two census commands in the wrong form (a package directory, then `--project`);
     - the `cargo test --lib prove` filter, which ran 0 tests;
     - my first `.stderr`-only bless, redone with `.asserts` and `main() throws`.
4. **One change that would have saved the most:** the brief should say "a change to a `prove*`/`prover*` file needs `WALK_VERSION` raised in `bounds_proven.nika`; raise it before the first cycle". That would have saved one re-proving `lower-std`.
5. **What the issue lacked:**
   - `wrong I4`: the issue's census command `nikaia check --asserts packages/logic-sound` fails with "Is a directory"; it has to be `.../src/main.nika`.
   - `rules-gap`: the issue did not say the refutation note prints model values, which D2 forbids for value names.
   - `knowledge: Ledger and bounds proofs | a change to the walk's files must raise WALK_VERSION in bounds_proven.nika, which re-proves std on the next lower-std.`
6. **Traps the next builder will meet:**
   - Fact: Core | `nikaia check --asserts` takes a file (`packages/X/src/main.nika`); a package directory fails with "Is a directory" and `--project` is refused.
   - Fact: Lowering | a pre-push `expectations` red can predate your change (`let_moved_read_again` and `a_moving_field_taken_out_of_a_parameter_still_keeps_it` were red on 967e69371); run the old binary on the failing test before chasing it.
   - Fact: Ledger and bounds proofs | a test with unproved claims needs an empty `NAME.asserts` created before `--bless`; otherwise only the `.stderr` refusals get recorded, and proved claims show only by their absence.
7. **For the next builder in this area:**
   - Fact: Ledger and bounds proofs | value names: the marker `"<name> ="` in `scope.ints` (`value_key`, `prove_terms.nika`), enum cases pinned as `"=case E::C"` by `prover_pin_cases` (`prover_walk.nika`), and refutations filtered by `values_said` (`prover_state.nika`).
   - Fact: Ledger and bounds proofs | logic-sound census (2026-12-20, fa898af02 vs 967e69371): not-a-whole-number 44→30, nothing-shows-it 9→23, not-a-comparison 8→8, and none of the 14 `ruled.why` claims is proved yet.
