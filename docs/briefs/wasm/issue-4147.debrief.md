1. **Most time:** working out where the new decision should go and what to number it. The highest decision in ADR-284 is D34, so "after D22-D25" meant D35 placed out of order. That plus reading A.2 and 15.3 to place the sentences took about five turns. Nothing was slow.
2. **Looked up:** the ADR-284 headings (D1-D34), the line that groups the decisions, the line numbers of A.2 and 15.3 in `30-nikaia-tooling.md`, and that `adr-001.md` and `adr-037.md` exist. The brief could have given the file paths and said "the next free number is D35".
3. **Checks:** `pre-push.nika` (useful: it checks ADR references and fmt) and the `commit.nika` dry run. None were wasted. I built nothing and ran no tests, which was right for a text-only change.
4. **One change:** for a text-only issue (spec or ADR), the brief should say "no build, no lower-std; pre-push plus commit only" and name the target files and sections. The long builder rules on cycles and probes are noise for such a run.
5. **Issue gaps:**
   - `rules-gap`: the issue says "a numbered decision after D22-D25" but not that D26-D34 already exist, so the new one must be D35 placed out of numeric order. No rule asks an issue to name the free decision number.
   - `knowledge: Core | Part III is docs/specification/30-nikaia-tooling.md; Appendix A.2 is near line 2059 and 15.3 near line 992.`
6. Fact: Core | An ADR's next decision number is the highest D in the file plus one, even when it goes into an earlier section, and the decision-grouping line in section 4 must list it too.
   Fact: Core | A spec or ADR edit that adds no code block needs only `pre-push.nika` (its index, fmt and adr-refs checks); `tests/specification` changes only when a code block is added or changed.
7. Fact: none
