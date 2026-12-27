1. **What cost the most:** little overall. Installing elan before checking the book format was one wasted step. Finding that the cited ADR is missing took two greps.
2. **What I had to look up:** the book's entry format (`R(…)`, `S…[…|…]` and `st:` logs), and the fact that `st:` logs leave the query's clauses out (`sv_check_trimmed`, `sv_check.nika:81-117`). I also had to establish that ADR-prover-foreign-checker-v1 is in neither the checkout nor `origin/develop`. The brief could have handed me all three.
3. **Checks:** I read `git log` for earlier runs and grepped for the ADR. I counted certificate and step kinds over `packages/logic/nikaia.proofs` and read `sv_step_from` and `sv_check_from`. The elan install was wasted, and so would have been anything Lean-side before the survey.
4. **One change:** a builder.md line: "When an issue builds a reader or checker of a data file, count the shapes its *Done when* names in that file before setting up any tooling."
5. **What the issue lacked:**
   - `broke I3`: it cites ADR-prover-foreign-checker-v1 D1–D5 and §6, and no such ADR exists.
   - `wrong I2`: "Where it stands" implies book entries carry Input/Learn/Delete step lists. The book holds no question clauses and no `i`/`d` step, and no entry is clausal-only.
   - `rules-gap`: an issue that checks a file format should quote one real entry and name the data the check needs from it, here the CNF.
   - `knowledge: Prover | nikaia.proofs keys each entry on a hash of the question, so the question's clauses can only be rebuilt by the prover.`
6. **Traps for the next builder:**
   - `Fact: Prover | A "st:" log in nikaia.proofs is the trimmed form: its first entries are the query's clauses, which it does not write, and in packages/logic at bccc04a3b none of the 51 logs holds an i or d step.`
   - `Fact: Core | Before building against an ADR an issue cites, grep docs/specification/adr/ for its name; issue #4294 cited one that does not exist.`
7. **For the next builder in this area:**
   - `Fact: Prover | packages/logic/nikaia.proofs at bccc04a3b (2026-12-20): 72,536 lines; proved R 50,151, proved S 7,562, proved st: 51; steps in the st: logs c 136, l 116, r 94, f 51.`
   - `Fact: Prover | Book certificate formats: R/S are parsed by lg_certificate_from (logic_normal.nika:408), step logs by sv_log_of/sv_step_from (sv_ask.nika:299).`
   - `Fact: Prover | Step logs ("st:") also appear in packages/parser-generator/nikaia.proofs and packages/yaml/nikaia.proofs.`
