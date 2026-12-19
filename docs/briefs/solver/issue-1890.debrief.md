1. **Most cost:** the step-2 experiments. I tried four selection variants, each a hand edit of the lowered `bounds_walk.rs` plus a `fast` build (about 5 min), then a check of `packages/logic` (about 1 min). My timings misled me twice: a first run of a new binary is cold, and machine load varies. Sorting the 125 sites by hand also cost about 15 turns.
2. **Looked up:** ADR-306 now lives in `docs/history/adr/`; its D1/D2 are in `adr-prover-found-facts-v1`. Also the selection code (`bounding_nearest`, `bounding_known`, `most_facts` in `bounds_walk.nika`) and the fact that the arena shares variables but makes a new node for every other term.
3. **Checks:** `check --bounds` over the package (useful), `--bounds-trace` at 947/949/951 (decisive), the scratch probe generator (decisive), pre-push. Wasted: the trace at 2152/2153 (derived claims at a call are not traced by line) and the exp2 variant (counting by node id dedupes nothing).
4. **Change that would save most:** builder-facts should say, for a walk change, "time it warm, two runs, against a binary of the same profile, before reading proofs; the walk's time is the gate." I would have dropped the variants two builds earlier.
5. **What the issue lacked:**
   - `broke I5`: the decision named sv_sat 960/967/971 with no probe output on a commit; 967 and 971 are proved today.
   - `wrong I7`: the step-2 premise that the (a) rules are missing is false for sv_sat 951. The rule exists and the 48-fact selection drops the fact.
   - `rules-gap`: the issue sets no time budget for a walk change.
   - `knowledge: Prover | rules_element_facts gives one x >= 0 per index rule, and equal facts are separate arena nodes, so copies fill the 48 places.`
6. Trap facts:
   - `Fact: Prover | A bounds_walk.nika change can be tried without the 10-minute re-proving lower-std: edit lowered/bounds_walk.rs by hand, cargo build --profile fast, measure, then restore the file from a saved copy.`
   - `Fact: Core | Time a new binary on its second run; the first run is cold and read about 2x slower in this run.`
   - `Fact: Prover | Derived claims checked at a call print no goal under --bounds-trace LINE ("no goal"); compare the derived rows of the two --bounds outputs instead.`
7. Facts for the next builder in this area:
   - `Fact: Prover | check --bounds packages/logic/src/main.nika on b5dcd0ea0 (2026-12-05): 1393 indexes, 710 proved; 125 element-of-a-named-list sites sorted in docs/solver-workload.md 8.7.`
   - `Fact: Prover | The same check takes 41-53 s warm with a fast build (2026-12-05, b5dcd0ea0); the three bounding_nearest variants (goal-name facts first, copies counted once, both) took 79-101 s.`
   - `Fact: Prover | sv_sat 951 is checked only because bounding_nearest drops top >= 0 under the 48 cap; a scratch probe with heap: Vec[u32], place and eight per-variable lists reproduces it, and seven lists prove.`
