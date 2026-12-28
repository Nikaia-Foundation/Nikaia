1. **Cost:** the most time went on three full cycles (build, `lower-std`, probe matrix) plus two long test sweeps. One cycle was forced by develop being merged under me during the interruption, one by a regression of my own (`let text = self.out` in a `mut self` method became a view). Formatting last cost one more `lower-std` and build.
2. **Looked up:** how a returned place becomes a view (`handed_kinds`, `lent_field`, `lent_walk`, and `hb_text_field_roots` for the signature), and ADR-views-v5 D18/D20 (a `let` over a `mut self` field takes it out). The brief could have named both.
3. **Checks:** probe matrix, 14 test filters in both settings, unit tests, clippy, fmt, warnings, unproved, pre-push, and the new test on the old compiler. The unit filter ran only 1 test, so it showed almost nothing. The first sweep was mostly repeated later, and overlapping filters (`view`, `lent`, `handed`) reran the same programs.
4. **One change:** builder.md should say to run `nikaia fmt` before the cycle, and for a `text_tiers.nika` change name the filters `back`, `self`, `text`, `return`. `back` found the regression that my first eight filters missed.
5. **Issue:**
   - `wrong I7`: the suspected `unkept` cause is false for a walk of a parameter.
   - `rules-gap`: it did not name the neighbouring case that must stay a take (`let text = self.out; self.out = String(); return text`).
   - `knowledge: Lowering | A returned place becomes a view only through handed_kinds and lent_field in text_tiers.nika, so a name must carry that fact from tier_let and tier_assign.`
6. **Traps:**
   - Fact: Core | Run `nikaia fmt` on changed compiler sources before the build cycle, since a re-wrapped line changes `LOWERED_DIGEST` and forces another `lower-std` and build.
   - Fact: Lowering | In `text_tiers.nika`, `walk.lent_self` is also true for `mut self`, so check `changed_self` before treating a `let` over its field as a view.
   - Fact: Core | `either_text_tuple_return` fails (NK1102, NK1104) on the unfixed binaries 0e0e2315028f and b29c5730243b (2026-12-26), so compare with an old binary first.
7. **Work area (new section, Text views and tiers):**
   - Fact: Text views and tiers | Key files are `text_tiers.nika` (tiers and signature pass), `check_takes.nika`, `check_boundary.nika` and `emit_stmt.nika`; check with `nikaia test --both-settings --project tests/compiler --filter back`, 266 passed on 2026-12-26 (tree of 493a09fb before its final re-wrap).
   - Fact: Text views and tiers | Three shapes were still open on 2026-12-26 (493a09fb): a named element of a list made in the function (NK1104), `let q = p; return q.name` (NK1131), and a list changed in its own loop before the return (NK1343).
