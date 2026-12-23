1. **Most time:** long builds and waits (`lower-std` plus build about 7 min, pre-push over 10 min), then bisecting `solver_regress` through about six 2.5-minute solver builds before comparing the two sides of merge 3fe6172c6e.
2. **Lookups:** why each expectation had moved (7110a720ea, a9dae71eda, 8f59ad5608), that `is_operand` refuses a leading `/`, and that the work log is `target/drive-work.log`.
3. **Checks:** the targeted tests, warnings, clippy and pre-push were useful (pre-push caught the stale logic ledger). Three probe rounds on `ring` variants, and reverting single hunks of 73c97186a5, were wasted.
4. **One change:** have the QA input list, for each red test, the unpushed commits and merge parents that touched its area or expectation.
5. `rules-gap`: no rule asks the QA input to name the culprit commit per red test, or to list warnings among its red steps (it says 5 steps and omits them).
   `knowledge: Core | For a test red after a queue merge, run it on each merge parent with a git archive copy before reverting single hunks.`
6. `Fact: Core | process::is_operand refuses a leading "/" as well as "-", so it cannot guard an absolute path such as drive_abs returns.`
   `Fact: Core | An it probe or test program that needs a solver question or a nikaia.proofs entry goes empty when the cheap tier settles it; use a parity claim over three ±1 numbers.`
   `Fact: Core | An edit to a packages/logic .nika needs "cd packages/logic && nikaia build" and its nikaia.derived and nikaia.lock committed, or pre-push's derived step is red.`
   `Fact: Core | The driver's work log is target/drive-work.log: run "nikaia run scripts/workgate.nika -- --log target/drive-work.log".`
7. `Fact: Ledger and bounds proofs | 2026-12-23, ae6f072f: the work gate sums one WORK line per dependent's build, so a new dependent of packages/logic (logic-sound) raises its files' walks (sv_walk 2257 vs 806).`
   `Fact: Ledger and bounds proofs | 2026-12-23, ae6f072f: "valgrind --tool=callgrind target/release/nikaia check --bounds benches/compile/gate.frozen" takes 13 s and counts 1080523068 Ir, about 94 % inclusive in bounding_stmts.`
