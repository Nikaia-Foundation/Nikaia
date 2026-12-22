1. **Most time:** three lower-std/build cycles (about 10 minutes each). One cycle went on the text-tiers try for the `Vec[String]` case, and one more on putting it back. Reading the code path also cost turns: `keeps.nika` (ledger column) → `check_arguments` → `check_takes` (NK2105) → `emit_core_args`.
2. **Looked up:**
   - The issue never said where the caller's NK2105 is raised (`check_arguments.nika`, the `kept`/`hands_over` block; `check_takes.nika` `data_handed_over_is_used_again`).
   - That `FnContract` has one literal (`ty.nika` `empty()`), so a ledger column that is not spelled is cheap to add.
   - That `keep_marks_body_keeps` already answers "kept only by a literal that stays".
3. **Checks:**
   - Useful: the probe matrix on the old binary, the negative probes (give/store/put), `--known`, the filtered tests in both settings, clippy, the pre-push expectations step.
   - Wasted: the `keeps` unit-test filter (it matched 0 tests) and the text-tiers cycle.
4. **One change:** builder.md could say that a fix which removes a refusal needs the refusal's site in check_* plus a ledger column. Point to `copies_whole` as the pattern for a contract column that is not spelled.
5. **What the issue lacked:**
   - `wrong I7`: the Found says no pass lends a list position, and frames the choice as a view field or a caller clone. That was right, but it named no checker or emitter site.
   - `knowledge: Lowering and lower-std | A ledger column that is not spelled (like copies_whole) needs only its field and the one literal in ty.nika FnContract::empty().`
   - `rules-gap`: the decision comment added a second shape (`Vec[String]` with a `ref` callee) without a probe of today's output. That shape fails for a different cause.
6. Traps the next builder will meet:
   - `Fact: Core | target/fast/nikaia fmt rewrites the continuation indent of multi-line conditions in check_arguments.nika and check_takes.nika, so edit those files without fmt or the diff covers the whole file.`
   - `Fact: Lowering and lower-std | In text_tiers.nika, demoting every declared list local handed whole (elements_handed) turns literal text lists owned across packages (logic sv_smtlib_test_rows); do not widen it that way.`
7. Ledger and keeps:
   - `Fact: Ledger and bounds proofs | held_whole (keeps.nika keeps_held_whole) plus the held_copies fact let a caller copy what a callee only holds in a literal that stays (a46ef93c, 2026-12-16); a caller in another package and a hand-over inside a loop are not covered yet.`
