1. **Most turns and time:** two things.
   - Learning how the prover models `self` fields, entry values and history (`prover_scope`, `prover_assign_term`) before I could place the claim.
   - `nikaia fmt` on `prover_walk.nika` and `prover_state.nika`. It rewrote about 250 lines of HEAD that were not fmt-clean, so I had to rebase my hunks onto the unformatted file.
   - Also one wasted build cycle on text refusals: `head[0..<at]` (NK1214), `chars()` (NK1353), and `plain` used again after `??` (NK2105).
2. **Looked up that the brief could have handed me:**
   - the D9/D6 wording;
   - where `iterator_resumed` lives (`traits.nika`);
   - that `Item::Impl` carries `words`;
   - that std has no Nikaia `impl Iterator … resumes(…)`;
   - the text-cut idiom (`before(at.start)`).
3. **Checks run:**
   - the issue probe on the old binary, plus a `sized` probe that showed D6's step proof is unbuilt;
   - two build cycles;
   - the 3 new tests and the 4 tests from #3832 with both settings;
   - the prover lib unit tests, which were wasted: 0 tests matched;
   - pre-push and `--only expectations`;
   - the commit dry run.
   The first cycle was half-wasted on refusals that `check` on the one file would have shown in seconds.
4. **One change that would have saved the most:** builder.md should say: "Run `nikaia check FILE.nika` on each edited compiler `.nika` before the first cycle, and never run `nikaia fmt` on a file that was not fmt-clean in HEAD (check with `fmt --check` on a copy first)."
5. **What the issue lacked:**
   - `wrong I5`: *To build* 4 assumes std's line walk is a Nikaia `resumes` impl. There is none (it resumes through `std.contracts`).
   - `rules-gap`: the issue did not say that D6's `sized` step proof is unbuilt, which the `sized` half of the claim builds on.
   - `knowledge: Syntax gaps | an impl head with several words parses only when the bare words come last (`resumes(…) sized` works, `sized resumes(…)` does not)`.
6. **Traps:**
   - Fact: Core | `nikaia fmt` on a compiler `.nika` can rewrite unrelated hunks of HEAD that are not fmt-clean; diff against `fmt(HEAD)` and keep only your own hunks.
   - Fact: Syntax gaps | text has no `[a..<b]` slice and no `chars()`; cut with `s.before(at.start)` / `s.after(at.end)` after `find`.
   - Fact: Lowering | a `String?` read with `x ?? ""` is moved; read it a second time through another binding (such as `key`) or clone it first.
7. **Work area (prover):**
   - Fact: Ledger and bounds proofs | a prover claim inside one method: set walk state in `prover_function` (`prover_walk.nika`), hook `Expr::Throw` in both `prover_expr_stmt` and `prover_calls_in`, and report only when `!walk.state.collecting`.
   - Fact: Ledger and bounds proofs | an NK1300 that must stay an error under `unproved-claims = "warn"` is excepted by its message prefix in `project_check_let_unproved_claims_through` (2026-12-14, commit 98f894ec1).
