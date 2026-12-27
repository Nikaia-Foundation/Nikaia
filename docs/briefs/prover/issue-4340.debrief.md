1. **Most turns:** making the new test stable. Untraced runs took a walk from the shared walk cache and showed "proved", so the test flickered until each run got its own `NIKAIA_CACHE_DIR`. Before that, tracing the cause through `rules_settle` and `report_checked` cost turns too.
2. **Looked up:**
   - The ADR-369 D4 amendment: a stale book seed after a method edit is by design.
   - That a `check` takes a cached walk whatever the book holds (ADR-prover-loops-v1 D19).
   - That a change to the walk's files must raise `WALK_VERSION`, and what x and y mean. I only learned this from pre-push turning red.
3. **Checks run:** shape (1) on `packages/logic` (plain, `:2834`, `:1670`), the small stale-book probe, the test against the old and new binaries, two cycles, clippy, the `bounds_report` unit tests and pre-push.
   - Wasted: the `bounds_report::` unit-test filter (0 tests matched).
   - Wasted: the first cycle, which a known `WALK_VERSION` raise would have folded into one.
4. **One change:** builder.md should say that a change to any `bounds_*.nika` walk file raises `WALK_VERSION` in `bounds_proven.nika` ("in doubt, x"), so it goes into the first cycle.
5. **What the issue lacked:**
   - `wrong I7`: the suspected cause (the order of the walk) was false. The cause was the trace path: `rules_settle` ran an unseeded rule search in a traced body, and `report_checked` took its verdict from the traced walk. The supervisor's comment had already settled this.
   - `knowledge: Ledger and bounds proofs | a test that compares check --bounds runs needs its own NIKAIA_CACHE_DIR, because a cached walk is taken whatever the book holds.`
6. Facts for the next builder:
   - `Fact: Core | nikaia fmt rewrites about 760 lines of HEAD's crates/nikaia-compiler/src/bounds_rules.nika, so put your own hunks back onto HEAD's text by hand instead of committing the reformat.`
   - `Fact: Ledger and bounds proofs | a change to a walk file needs WALK_VERSION raised in bounds_proven.nika (pre-push check walk-version), followed by a lower-std cycle.`
7. Facts for the same work area (Ledger and bounds proofs):
   - `Fact: Ledger and bounds proofs | cd packages/logic && nikaia check --bounds src/main.nika [--bounds-trace sv_simplex.nika:2834] gives sv_simplex 493 indexes, 229 proved, both plain and traced (2026-12-20, commit 8874046a); before the fix a trace at :1670 gave 235.`
   - `Fact: Ledger and bounds proofs | rebuilding packages/logic/nikaia.proofs at 206c77770 added 4588 questions, and a second build gave the same file (2026-12-20, commit 2a0b82ef).`
   - `Fact: Ledger and bounds proofs | the verdict comes from report_checked in crates/nikaia/src/bounds_report.rs; the traced rule search is in rules_settle in crates/nikaia-compiler/src/bounds_rules.nika; the test is tests/compiler/tests/a_bounds_trace_line_leaves_the_verdicts.nika.`
