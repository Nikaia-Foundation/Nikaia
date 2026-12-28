1. **Cost:** machine time, not turns. The shuffle runs, two whole-sample runs (about 37 min each) and the confirmation run (about 90 min) dominated. One queue of samples gave nothing because `compare` refuses paths outside its working directory.
2. **Looked up:** how the rod is built and called (`--stats xor:budget=N,elim=E`), that `solver.nika` needs `target/fast/nikaia`, and where `bound_limit` sits.
3. **Checks:** the package's `nikaia test` once (216 passed, 4 failed on pinned figures), those four again with `--both-settings` after the bless, the new test at bounds 16 and 2, and pre-push. None wasted. I did not rerun the whole package after the bless, and the SMT benchmarks were not measured.
4. **One change:** the brief should name the measure recipe (shuffle script, rod call, `compare` run from the tree's root), and ask for the keep-or-drop rule before the first run.
5. **Issue:**
   - `wrong I7`: it takes all three losses as harm; over shuffles two are chance and the third is 1.9 times the median conflicts, not 13.
   - `rules-gap`: no rule asks that a loss seen in one deterministic run be checked on shuffled forms before it is filed as harm.
6. **Traps:**
   - Fact: Core | `scripts/solver.nika` failed under the sat-search pin f0fa18f5 with NK1343 (lines 2949, 2953); run it with `target/fast/nikaia` (2026-12-25).
   - Fact: Core | `solver.nika compare` refuses files and records that are not below its working directory.
   - Fact: Core | A change to the SAT search's defaults moves exact figures in `packages/logic/tests/a_sat_*.stdout`; check that the answers are unchanged, then `--bless`.
7. **Work area:**
   - Fact: SAT search | The search is deterministic, so repeats show no noise: shuffle names and clause order (`target/research/issue-5111/shuf.py`, `conf.py`, not committed) and compare medians.
   - Fact: SAT search | Elimination's knobs are in `sv_inproc()` in `packages/logic/src/sv_inproc.nika`; `bound_limit` is 2 since 175b8ac7 (2026-12-26).
   - Fact: SAT search | On 4 shuffles of 34 files at 60 s, solved of 136: no elimination 71, bound 16 76, bound 2 79; 2 against 16 is within chance (2026-12-25, 6571077e9f with experiment knobs).
   - Fact: SAT search | Bound 2 lost both polynomial-multiplication files on those shuffles, 0 of 8 against 4 of 8 with 16 (same run).
