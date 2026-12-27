1. **Most cost:** working out how the opened walk is built. That meant reading `bounds_proven.nika`, `bounds_rules.nika` (`rules_settle`, `rules_give`) and the two ADR amendments, about 15 turns. The two cold `packages/logic` checks took about 6 minutes of wall time, but they settled the question.
2. **Looked up that the brief could have handed me:** the 2026-12-20 amendment to ADR-prover-found-facts-v1 D3 (#4221 already limits the opened walk to what an opened field reaches). Also that `unproved` runs its own closed walk without loops (ADR-prover-loops-v1 D10), and that `NIKAIA_WORK_LOG` marks opened walks with `opened`.
3. **Checks:** the binary against HEAD, the work log at `allow` and `warn` (run in parallel, so the wall times were useless; the walk counts were not), then a timed CPU run one after the other. None was wasted except the parallel wall times. I never read `docs/issues.md`, so the I-numbers in my report are guesses. My 1.7 % for the opened walk is estimated from its share of asks, not measured.
4. **Change that would save the most:** an issue that sets a cost target should give the current cost split of what it targets ("warn − allow = X, of which the opened walk = Y"). Without it, a builder can only find out whether the item is worth building by measuring.
5. **What the issue lacked:**
   - `wrong I7`: it puts `warn`'s extra cost on the opened walk without marking that as suspected. The work log shows it is about 19 % of the extra walks; 81 % is `unproved`'s closed walk without loops.
   - `broke I5` (not checked against `docs/issues.md`): the *Done when* gives no figure and does not define "the second bound's share".
   - `rules-gap`: item 1 does not say how one yes/no ask answers two bounds, or where an opened rule's facts may be given in the middle of a body.
   - `knowledge: Ledger and bounds proofs | at warn, bounds_report.rs unproved runs a closed walk without loops per file besides the opened walk.`
6. **Traps:**
   - `Fact: Ledger and bounds proofs | NIKAIA_WORK_LOG writes one WORK line per walk of a file (an opened walk carries "opened"), so counting lines per file tells which extra walk a setting adds, with no build.`
   - `Fact: Core | two timed runs started side by side share the cores, so their wall times cannot be compared; time them one after the other and compare user CPU.`
7. **For the next builder in this area:**
   - `Fact: Ledger and bounds proofs | measure the cost of warn with a copy of packages/logic, target/ removed, NIKAIA_NO_CACHE=1, an empty XDG_CACHE_HOME, and nikaia check src/main.nika --unproved-checks=allow|warn, run one after the other.`
   - `Fact: Ledger and bounds proofs | 2026-12-21, a3b02c91b: packages/logic user CPU allow 220.7 s, warn 239.3 s (+8.4 %); work log allow 43,478 walks, warn +12,528 closed walks without loops (unproved) and +2,955 opened walks.`
