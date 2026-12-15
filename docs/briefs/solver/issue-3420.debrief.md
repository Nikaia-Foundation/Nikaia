1. **Most time:** finding rod files where the SAT core does real work. That took timing about 1,100 files (8 min) and profiling 5 with callgrind, and the SAT core turned out to be under 1 % of every file. Next was the interrupted session, which lost the A/B and the bounds run of the split.
2. **Looked up:** how the rod calls its binary (`solver_command`: `BIN new:cases=N FILE`). Also that `check --bounds` needs a FILE argument. And ADR-prover-found-facts-v1 D2/D15, to judge whether a literals-only list could get an element bound at all.
3. **Checks run:**
   - Useful: `check --bounds` of HEAD's file (80 s), the rod build ×2 (2.5 min each), the callgrind A/B on 7 files, `lower-std`, the package build for the ledgers, pre-push.
   - Wasted: the full-set native timing (only used to pick files), and the bounds run of the split, which the interruption lost.
4. **One change:** name the rod files where SvSat carries weight (the tta_startup and c_inference files), and give a ready A/B command for two rod binaries.
5. **What the issue lacked:**
   - broke I7: the cause wasn't marked traced or suspected (it held on reading `attach`).
   - rules-gap: the decision's (b), "sorted as a reason", doesn't say whether that means a new reason text in bounds_reasons.nika or a source note.
   - knowledge: Prover | the SAT core is under 1 % of the instructions of every rod file profiled, so a layout change in sv_sat moves the rod by at most about 0.1 %.
6. **Traps the next builder will meet:**
   - Fact: Core | A comment-only change to a packages/logic `.nika` turns pre-push's `derived` check red until `cd packages/logic && nikaia build` re-records nikaia.derived and nikaia.lock, which go into the commit.
   - Fact: Prover | `nikaia check --bounds FILE` on a package file rewrites the package's nikaia.contracts/derived/lock/proofs in the tree; put back HEAD's copies if the change is dropped.
7. **For the next builder in this area:**
   - Fact: Prover | A/B two rod builds with `valgrind --tool=callgrind --callgrind-out-file=/dev/null target/solver-rod/<hash>/solver_rod new:cases=1099511627776 FILE`, and read `Collected`.
   - Fact: Prover | `scripts/solver.nika -- build` (about 2.5 min) builds the rod from the working tree's packages/logic, without `lower-std`, into target/solver-rod/<hash>.
   - Fact: Prover | Splitting sv_sat's arena into literals and 4-word headers cost +3,403,347 Ir over 7 rod files (+0.03 %), tta_startup 15nodes +1,954,612 (2026-12-12, HEAD c719b5385, #3420).
   - Fact: Prover | SvSat's own instructions: ring_2exp4_5vars_3ite_unsat 7.4M of 9.34G Ir, tta_startup 11nodes about 23M of 1.38G (2026-12-12, c719b5385).
