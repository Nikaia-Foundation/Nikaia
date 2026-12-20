1. **Most turns and time:** the QF_LIA check at 10 s over 581 files, and before that getting z3 reference runs to compare against. The issue's probe also needed about 15 minutes per run after the fix. Before the fix it aborted at 22 s, so reproducing was cheap; confirming the fix was not.
2. **What I looked up:** how to run a probe on a scratch file, since `scripts/probe.nika --file` refuses a path outside the checkout. I also had to find out how `compare` gets z3 figures without running z3 again. I found the cause with gdb (8112 frames), not from the issue.
3. **Checks run:**
   - **Paid off:** gdb at the abort, and the issue's probe before and after the fix. The new test run against the unfixed `sv_simplex.nika` (it overflowed the stack), the whole `logic` package (99 passed), pre-push and `nikaia fmt` were all needed.
   - **Partly wasted:** the two trace rods with `eprintln` edits. gdb alone had already shown the frames repeating.
   - **Partly wasted:** retiming the one loss, `large-int_from_list-prp-53-48`, on both rods. It took 9.5 s on HEAD's rod and 9.1 s on the fixed one, so it was load, not this change.
4. **One change that would save the most:** builder.md could say that for a stack overflow, the first step is gdb `bt` at the abort and counting the repeating frames. That settles a suspected cause in one turn.
5. **What the issue lacked:**
   - `wrong I7`: it suspects `check_node`/`cut_check`, which were only 9 frames deep. The real recursion is the i64/BigInt hand-over `resume` → `big_feasible` → `feasible_from`.
   - `broke I5`: Done when gives no time bound for the probe, which takes about 15 minutes to reach `unknown (cases)`.
   - `knowledge: Core | package tests build logic at opt-level 0, so a stack-depth test overflows with far fewer frames than the release rod`.
6. Traps the next builder will meet:
   - `Fact: Core | a bare join on PATH is the benches/overlap Rust binary, so use /usr/bin/join in shell pipelines`.
   - `Fact: Core | scripts/probe.nika --file refuses a path outside the checkout, so run a scratch probe with target/fast/nikaia run in its own directory`.
7. For the next builder in the solver area:
   - `Fact: Solver | sv_simplex.nika feasible now loops over SvStaged (Answer/Big/Small) from feasible_from, big_feasible and resume; a new stage hand-over must return SvStaged, never call the other stage (2026-12-19, 4c970dbb)`.
   - `Fact: Solver | unsat-cut_lemma_01_005 with gomory and cases=100000000 gives unknown (cases) 227162 in 14m49s, about 2.75 pivots and 2.8 ms per i64/BigInt crossing (2026-12-19, 4c970dbb)`.
   - `Fact: Solver | QF_LIA compare --timeout 10: 571/581 solved, 0 wrong, against 554 in target/research/qflia.tsv (2026-12-19, 4c970dbb)`.
