Result: done
Files: packages/logic/src/sv_simplex.nika packages/logic/tests/a_check_that_crosses_to_bigint_often_keeps_its_stack.nika packages/logic/tests/a_check_that_crosses_to_bigint_often_keeps_its_stack.stdout packages/logic/tests/smtlib/cut_lemma_01_005.smt2 packages/logic/nikaia.contracts packages/logic/nikaia.derived packages/logic/nikaia.lock packages/logic/nikaia.proofs
Commit: Solver: feasible loops over the i64/BigInt stage hand-overs instead of recursing
Body: gdb at the abort showed 8112 frames, all but about 20 of them `resume` -> `big_feasible` (inlined) -> `feasible_from` -> `resume`, about 4000 crossings. One check pivots out of i64, takes one BigInt pivot, narrows back (`big_leave`), and overflows again, about 2.75 pivots per crossing, until `pivot_limit` (100000), so up to about 36000 crossings in one check. `check_node`/`cut_check` were only 9 deep. Fix: `feasible_from`, `big_feasible` and `resume` return the new `SvStaged` (Answer / Big(count, counted) / Small(count)), and `feasible` loops over the hand-overs. Answers are unchanged, since each call was a tail call. New test: the issue's file with `cut_family=gomory,cases=1000,pivot_limit=6000` crosses 1131 times and answers `unknown (cases)`.
Fixes: #4065
Pushed: local 4c970dbb96dc3d9571a735f671fcf0af5ca81e16
Tests: packages/logic whole package 99 passed 0 failed (277 s). Probe `solver_rod new:cut_family=gomory,cases=100000000 unsat-cut_lemma_01_005.smt2`: before, stack overflow abort at 22 s; after, `unknown (cases) 227162/pre:l4f0` at 14m49s. The new test failed on the unfixed sv_simplex.nika (`thread 'main' has overflowed its stack`) and passes with the fix. `compare --timeout 10 --files target/smtlib/qflia` (z3 from the reference's runs): ours solved 571/581, wrong 0, disagree 0. The reference `target/research/qflia.tsv` has 554. Its one per-file loss, `nec-smt/large-int_from_list-prp-53-48` (6.4 s in the reference, now a timeout), takes 9.5 s on HEAD's rod and 9.1 s on the fixed rod (both `proved 11`), so the loss comes from load or the rod's age, not this change. pre-push green. nikaia fmt clean.
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Solver: a check that crosses between the i64 tableau and the BigInt stage many times no longer overflows the stack. The two stages hand over through a loop in `feasible`, not by calling each other (#4065).
Issue: wrong I7: the growing recursion is `resume` -> `big_feasible` -> `feasible_from` (the i64/BigInt stage hand-over within one check), not `cut_check`/`check_node` (9 frames deep at the abort); and the probe's time with the fix (about 15 minutes to `unknown (cases)`) is not stated as a bound in Done when
Owner: none
Comment: none
Friction: a bare `join` on PATH is the benches/overlap Rust binary (panics on text input), so coreutils needs `/usr/bin/join`; `scripts/probe.nika --file` refuses a scratch path outside the checkout
Disk freed: scratch target/fz4065 and two trace rods removed; target/nikaia-project-tests 569M, / 44G free (38% used), no new cache entry over 100 MB
Reviewed: e0994837ae9d9af0a99ca13af37269bc2bbd393f634b8530bf7c871b6d2a3a98
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfDULz92b3pCHuS9ox
