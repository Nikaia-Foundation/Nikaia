1. **What cost the most:** the issue's own probe, `check --bounds --bounds-trace 916 sv_sat.nika`. It ran past the 120 s tool timeout and moved to the background, and it printed the whole file's report, about 4,000 lines. The issue's line numbers were also 5 lines off from HEAD (960 → 965, 916 → 921, 941 → 946), so I had to search the trace for the site.
2. **What I looked up:** ADR-prover-array-terms-v1 D3, D4 and D8, and `sv_sat.nika`'s heap methods. Neither was needed in the end: `git log --grep='array-terms'` found 6c9cb72e7, whose message names `sv_sat.nika 960 self.heap[i]` as proved now. A grep on the issue's own site text would have found it first.
3. **Checks:**
   - Useful: the trace probe on HEAD, the git log searches, and reading the fixing commit's test `.bounds`.
   - Wasted: reading the ADR and the heap source before the git log search, and the `grep pair` pass over `bounds_rules.nika`.
4. **One change that would have saved the most:** for an issue the driver filed from a `Found:`, check whether a later commit's message quotes the Found's site text (`git log -400 --grep='<file> <line>'`) before running the probe. Fixers often say "X is now proved" in the changelog line.
5. **What the issue lacked:**
   - `broke I5`: the probe's line numbers were not tied to a commit, so they drifted. A probe should name its site by text as well as by line.
   - `wrong I7`: the cause it suspected, `rules_holding`, was false. The fixing commit traced the loss to `bounding_nearest` dropping the element claim in `heap_insert`.
   - `knowledge: Core | A Found filed by the driver may have been fixed the same day by a commit under another issue number, and that commit's Changelog quotes the site.`
6. Fact: Prover | `nikaia check --bounds --bounds-trace LINE packages/logic/src/sv_sat.nika` takes over 2 minutes and prints the whole file's report, so run it with `run_in_background` and grep the output for the site's text, not its line number.
   Fact: Core | A driver-filed issue's line numbers may predate later commits, so find its site by the quoted text (`grep -n 'self.heap\[i\]'`), not by line number.
7. Fact: Prover | On 2026-12-15 at HEAD 7651ee29d, SvSat holds `pair heap place`, and `heap_up` derives `start < self.heap.len()` from the calls on 921 and 946 (`check --bounds` of `sv_sat.nika`). The test pinning it is `tests/compiler/tests/a_derived_claim_on_an_element_is_taken_among_many_facts`.
