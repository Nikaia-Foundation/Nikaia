1. **Most turns:** the NK1308 taint check in `solver_run.nika`. It still warned on `--cases`/path values read from the budgets file when they went into a `Vec[Vec[String]]`, when `is_operand` sat inside `&&`, or when the value was `f"{i64}"`. It only passed with a flat Vec, `process::is_operand(cases)` as its own statement, and `"./"+path`. That took about 4 turns. Second was the seed ladder: 33 unknowns at 1024 rerun at 4096, 16384, 65536 and 262144, with `--timeout 120`.
2. **Looked up:** where the case budget is spent and charged (`sv_smt_check`, `sv_strategy_lineality`, `sv_strategy_turns`, the `SvTh` impls), that the seeds sit in `target/smtlib/qflia/seeds` and only two copies in `tests/solver/exact`, and the format of the last QF_LIA record (`target/research/issue-4234-qflia.txt`).
3. **Checks run:**
   - Wasted: the first `solver_run` run, which died on a parse error (`map(fn(p) ...)`), and a stale `sleep 900` wait job.
   - Useful: the 67 seeds at 1024 plus the ladder, the logic package (116/116), the six `solver_*` compiler tests (two re-recorded), the QF_LIA compare at 10 s (574/581, 0 wrong; 575 in the issue-4234 record), and pre-push (all green).
4. **One change:** have the brief say that `tests/compiler` tests also gate this change (`solver_regress` and `solver_run` pin case counts), and that a test which runs a rod over paths read from a file meets NK1308. Then the runs those tests need are planned up front, not found by a failure.
5. **What the issue lacked:**
   - `broke I4`: To build 3 says "seed files in the rod", but 65 of the 67 live in `target/smtlib`, outside the repository and outside CI. The issue did not say which ones a test can see.
   - `rules-gap`: no rule asks an issue that changes case accounting to list the tests that pin case counts (`solver_regress` RwMutex-RF-00 went from 2208 to unknown, the strategy pipeline test, the bigint stack test).
   - `knowledge: Core | A change to case accounting in packages/logic shows in tests/compiler solver_regress and solver_run, which pin exact case counts; run them with target/fast/nikaia.`
6. Traps the next builder will meet:
   - `Fact: Core | NK1308 loses an is_operand check on a value pushed through Vec[Vec[String]] or checked inside &&; bind and check it as its own statement, then push it into a flat Vec[String] for process::run.`
   - `Fact: Core | A change to a trait in packages/logic rewrites nikaia.contracts, .derived, .lock and .proofs; they belong in the commit.`
7. For the next builder in the solver area:
   - `Fact: Solver | Each theory check stops at its share (SvTh::stop_after, set in sv_smt_check); budgets for files past 1024 are in tests/compiler/tests/solver_run.budgets.txt (2026-12-20, 4ea4f6019).`
   - `Fact: Solver | 67 seeds at 1024 cases: 34 solved, 0 wrong; 66/67 under the listed budgets; cut_lemma_02_005 solves at no budget up to 262144 (2026-12-20, 4ea4f6019).`
   - `Fact: Solver | QF_LIA compare at 10 s (target/pin/solver/nikaia run scripts/solver.nika -- compare --timeout 10 --files target/smtlib/qflia): 574/581, 0 wrong (2026-12-20, 4ea4f6019, target/research/issue-4089-qflia.txt).`
   - `Fact: Solver | sage2 (exact copy) is refuted in 7722 cases at --cases 16384; RwMutex-r0100w0010-RF-00 in 3296 at 4096 (2026-12-20, 4ea4f6019).`
