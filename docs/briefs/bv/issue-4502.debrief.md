1. **Most time:** waiting on builds and test runs. The run had two lower-std cycles more than it needed, because the overflow showed up again in a new function after each fix: first `variables_once` (at the test's opt-level 0), then `lg_bool_known` (a 60 000-bit adder at opt-level 3). The two full logic package runs took about 5 minutes each.
2. **Looked up:**
   - How to build and run the rod (`solver.nika -- build`, then the binary with `ENGINE FILE`).
   - That `refuted N` in the rod's output means a checked model, i.e. sat.
   - That a package keeps its known-defect tests in its own `tests/known/` directory.
   - That logic is lowered into `lowered/logic/`, so a fix there needs the lower-std cycle.
3. **Checks:**
   - **Useful:** gdb on the crashing binary, which found all three recursions at once; the known test run before and after the fix; the whole logic package; pre-push; clippy on `nikaia-compiler`.
   - **Wasted:** the first whole-package run, because I changed `logic_search.nika` while it ran, so it had to be run again.
4. **Change that would save the most:** builder.md or the solver facts should say: "a stack-depth fix: check a wider instance up to the size bound, and the opt-level 0 test build, under gdb before the first cycle." That would have put all three fixes into one cycle.
5. **What the issue lacked:**
   - `rules-gap`: the Found named one recursion, while the same input overflowed two more functions after it. No rule asks a Found about a resource limit to check the whole path to the answer.
   - `knowledge: Probes | the rod's "refuted N" is sat with a checked model, "proved" is unsat.`
6. **Traps:**
   - Fact: Probes | A test that runs a package program builds it at opt-level 0, where the stack frames are larger, so a recursion that passes in the rod (opt-level 3) can still overflow in the test; run the test, not only the rod.
   - Fact: Core | `nikaia test` inside `packages/logic` rewrites `packages/logic/nikaia.lock` (the winnow-grammar rev); leave it out of your commit.
7. **For the next builder in the solver area:**
   - Fact: Solver | The solver's deep walks over terms (`SvTseitin::lit`, `variables_once`, `lg_bool_known`) now keep their own stacks; others may still recurse per node, so gdb `bt -20` on the rod binary names the one that overflows.
   - Fact: Solver | 2026-12-21, commit 4154e340a, rod at opt-level 3: ndist.b.20000 answers `refuted 3` in 2.5 s and a 60 000-bit ndist.b variant in 9.2 s; ndist.a.20000 stops on the memory budget.
