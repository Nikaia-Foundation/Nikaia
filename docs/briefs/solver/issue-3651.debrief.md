1. **Most cost:** threading the new `own` parameter through four walker signatures with `sed`. Line numbers shifted after the first insert, so I put the parameter in the wrong place three times and then had to fix placeholder arguments. A single Python edit would have done it in one turn. The waits for the build and the tests were long but unavoidable.
2. **Lookups:** ADR-369 D2/D3, the AST variant names (`TryCatch`, `StructLit`, `Stmt::Assign` fields), what `tr_checked_literal` rewrites a literal into, and that `.bounds` is an expectation file `--bless` writes. Naming `tr_given_elements` / `tr_rewrite_body` as the place where facts are given would have saved about 5 turns.
3. **Checks:**
   - Useful: the probe on the old and new binaries; the negative soundness probe (`push` outside the methods); the 39 candidate tests (found 7 to re-record); the old-binary runs of those 7; the `lower-std` fixpoint; clippy; pre-push.
   - Wasted: one `--details` call (it needs `--known`), and the first probe, which failed to parse because I pasted the issue's one-line flattening as it was.
4. **Change that would save the most:** builder.md should say that a prover or type-rule change moves `.bounds`/`.asserts` expectations. The touched tests are then "every `tests/compiler` program with a struct rule and a `.bounds`/`.asserts` file", plus the command that lists them.
5. **What the issue lacked:**
   - `wrong I7`: the suspected cause named only the `mut self` call; a bare construction already lacked the fact.
   - `broke I5`: the probe was flattened onto one line and does not parse as written (`} return n }`). It should be the snippet copied whole.
   - `knowledge: Ledger and bounds proofs | a local's given rule is inserted in type_rules.nika tr_given_elements, alongside the element-from-list case.`
6. **Traps for the next builder:**
   - `Fact: Probes | An issue's probe joined into one line with "/" separators must be broken back into statements: Nikaia needs a newline before a statement after a closing brace.`
   - `Fact: Scripts | nikaia test --details works only with --known; for a failing tests/ program, plain --filter NAME prints the expected/reported diff.`
   - `Fact: Ledger and bounds proofs | A new given fact in type_rules.nika also lists the rule's own claims (e.g. words.mask + 17) as proved rows in .bounds/.asserts, so re-record those tests and check that only rows were added.`
7. **For the same work area:**
   - `Fact: Ledger and bounds proofs | The tests a type-rule change can move are the tests/compiler programs with a struct rule (an indented assert) and a .bounds or .asserts file: 39 on 2026-12-12 at 90bdced4b, 7 moved by the fix for #3651 (9f806582).`
   - `Fact: Ledger and bounds proofs | target/fast/nikaia check --bounds F.nika and check --asserts F.nika on a scratch probe show each proved or checked index and each given rule assert within seconds, with no build.`
