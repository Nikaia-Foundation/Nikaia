1. **Most cost:** two extra lower-std/build cycles. I wrote `library_type_without` as a check that each side refuses on its own. So `Instant + Duration` was refused on the Duration side, and then `b - a` (left typed `?`) was refused through the right side. A probe of the e shape on the first binary would only have shown it after a build anyway. What would have saved the cycles is thinking through the two-sided rule before the build.
2. **Looked up:** where the binary and compound arithmetic sites are (`check_core_ops_outcome` ~655, `check_core_stmt_assign` ~3565); the unary check in `a_unary_operator_on_the_wrong_type`; how `type_key`, `ledger_text` and `TypeContract::empty` carry a ledger key; spans are made as `2.seconds()`, not `time::seconds(2)`; tests use `let mut`, not `var`.
3. **Checks:**
   - Ran: the 19-shape probe matrix (old and new binary), the new tests on old and new, filtered tests (simd, wide, time, duration, arithmetic, thread, operator), `check` of the scripts and example using time, clippy, pre-push plus expectations.
   - Wasted: the filters `instant` and `nk1191` (no tests matched) and the `--bless` before the `.stderr` existed (it writes nothing then).
4. **One change:** builder.md should say "`--bless` only rewrites an existing `.stdout`/`.stderr`: create the file first (`touch`), then bless". Writing it by hand with `sed` lost the tabs.
5. **What the issue lacked:**
   - `knowledge: Lowering | arithmetic is checked at three sites: check_core_ops_outcome (binary), check_core_stmt_assign (compound), a_unary_operator_on_the_wrong_type (unary); each needs a new arithmetic refusal.`
   - `rules-gap`: the decision named no operand shapes (`Instant + Duration` is accepted on the left type only, an unknown side stays open). Its probe gave the refused shapes but not the shapes that must keep working.
6. **Traps:**
   - Fact: Core | `nikaia test --bless` does not create a missing `.stderr`; touch it first, and never write it from the shown output, which prints a tab as `\t`.
   - Fact: Core | a test program's span is `2.seconds()` / `500.millis()` (methods on integers); `time::seconds` does not exist.
7. **Ledger work area:**
   - Fact: Ledger and bounds proofs | a new `[type]` key needs a field in `TypeContract` (ty.nika) plus its `empty()`, a branch in `type_key` (ledger.nika), a write in ledger_text.nika, and a row in Part III 13.5 (docs/specification/30-nikaia-tooling.md); lower-std then updates nikaia.proofs (+31 lines for #2122, 2026-12-12, commit 7eda3f7c0).
   - Fact: Ledger and bounds proofs | the `operators` key (#2122) lists a library type's arithmetic as `"+ time::Duration"`, `"* u32"`, `"u32 *"`, a bare `"+"`, `"neg"` or `"not"`; absent means NK1191.
