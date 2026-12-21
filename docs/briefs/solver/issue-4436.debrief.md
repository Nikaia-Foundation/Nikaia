1. **Most turns:** the compare run, roughly 128 files at 60 s each with 3 jobs. Close behind it was checking the issue's stale premise. Getting figures with minimisation off and on meant finding out how to reach the `xor` engine. The rod's `run` refuses `xor:` engines, so I called the rod binary with `--stats` myself.
2. **Looked up:** I had to find that minimisation already landed in b5c71965c (the #4075 r4 work). I also looked up where `sv_line_stats` sends `xor:` settings (`sv_rod_line.nika`) and the rod binary's path. The `use std::text` and NK1353 (`chars()`) rules for package tests were the remaining lookups.
3. **Checks:**
   - The fails-before run on a HEAD archive copy and the whole-package test were both needed. The package test caught 5 stats-line tests that had to be re-blessed.
   - The first pre-push run was wasted: the ledgers weren't staged yet ("derived stale").
   - My first uniq-based diff check of the re-blessed files gave a false alarm and cost a turn.
4. **One change:** issues with a "today X does not happen" claim should come with the command that shows it. This one would need the rod `--stats "xor:budget=30000,minimize=0|1"` line. I would have seen at once that #4441's figures were measured with minimisation off.
5. **What the issue lacked:**
   - wrong I7: "no literal is removed today" is false. `analyze` has minimised recursively since #4075 r4, and #4441 measured with minimize=0.
   - wrong I3: the body says the issue no longer waits for the mode switch (#4434), but the driver's comment says it does.
   - knowledge: Core | `compare --sat` runs our solver alone when kissat and CaDiCaL are missing, and their figures are only in §7.
6. **Traps:**
   - Fact: Core | A package change rewrites `nikaia.contracts`, `nikaia.derived`, `nikaia.lock` and `nikaia.proofs`; stage them with `Files:` or pre-push reports "derived stale".
   - Fact: Syntax gaps | In package tests, `text::parse_i64` needs `use std::text` (NK1117), and `str.chars()` draws NK1353; use `find`/`before`/`after`.
   - Fact: Core | Adding a field to the `sv_dimacs` stats line changes 5 tests' `.stdout` in `packages/logic/tests`; re-bless them and check that only the appended counters differ.
7. **Solver research:**
   - Fact: Solver research | `scripts/solver.nika run` refuses `xor:` engines. Run `target/solver-rod/<hash>/solver_rod --stats "xor:budget=30000,minimize=0|1" FILE`, which `sv_xor_line` parses in `packages/logic/src/sv_rod_line.nika`.
   - Fact: Solver research | Literals per learned clause at 30k conflicts, 2026-12-21 at 2d1262b2, minimize=1 (minimize=0): bitvector/9b5f767e 97.5 (236.3), hardware-verification/d672bdbc 59.7 (313.1), termination-analysis/ad9eb96b 36.3 (87.7). kissat: 27, 24, 28.
   - Fact: Solver research | `compare --sat --timeout 60 --jobs 3` on the #4071 sample, 2026-12-21 at 2d1262b2: 15 solved, 0 wrong, PAR-2 107.2 s, peak 2078 MiB (§7 at 731a2548: 11 solved, 110.7 s). Recorded in `target/research/issue-4436-sat.rec`.
   - Fact: Solver research | The next step is shrinking (all-UIP per level): learned clauses are still 1.3x to 3.6x kissat's length.
