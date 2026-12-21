Result: done
Files: packages/logic/src/sv_cnf.nika packages/logic/src/prover_arena.nika packages/logic/src/logic_search.nika packages/logic/nikaia.contracts packages/logic/nikaia.derived crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/logic/lowered.rs crates/nikaia-compiler/src/lowered/logic/lowered/sv_cnf.rs crates/nikaia-compiler/src/lowered/logic/lowered/prover_arena.rs crates/nikaia-compiler/src/lowered/logic/lowered/logic_search.rs packages/logic/tests/known/a_bv_wide_adder_is_encoded_on_its_own_stack.nika packages/logic/tests/known/a_bv_wide_adder_is_encoded_on_its_own_stack.stdout packages/logic/tests/a_bv_wide_adder_is_encoded_on_its_own_stack.nika packages/logic/tests/a_bv_wide_adder_is_encoded_on_its_own_stack.stdout
Commit: logic: the Tseitin encoder, the arena's variable walk and the model check walk a wide adder on stacks of their own
Body: Reproduced on HEAD 504c7aa55 (rod built from it, `solver_rod --stats new:cases=1099511627776 target/smtlib/qfbv/plain/vik/QF_BV-smt-lib-pspace__ndist.b.20000.smt2`: `thread 'main' has overflowed its stack` after 0.26 s; status sat). Cause traced (gdb): SvTseitin::lit -> parts -> lits -> lit, one frame set per gate (packages/logic/src/sv_cnf.nika). `lit` now encodes the terms below on a Vec of its own, in the order `lit_here` asks for them (`pending`, and `equivalence_pending` for the four terms `equivalence` reads first), so atoms and definitions come out in the recursion's order; `assert` splits on a stack too. With that fixed, the same probe at opt-level 0 (a package test) overflowed in TermArena::variables_once (prover_arena.nika, lg_refuted), and a 60 000-bit adder at opt-level 3 in lg_bool_known (logic_search.nika, lg_verify_model): both walk on a stack of their own now, same values and memo. After: ndist.b.20000 `refuted 3` (a checked model, sat) in 2.5 s; ndist.b.21996 `refuted 3`; a 60 000-bit ndist.b variant `refuted 3` in 9.2 s; 150 000 bits `unknown (overflow)` (ADR-solver-bv-v1 D7 bound). Test a_bv_wide_adder_is_encoded_on_its_own_stack (sv_line_stats on the tests' copy of ndist.b.20000, expects `refuted 3`) was committed first as a known defect, failed there (did not end successfully), and `nikaia test --known` moved it into tests/.
Fixes: #4502
Tests: logic package `nikaia test` whole: 151 passed, 0 failed (final tree); known test failed on the unfixed encoder, passes now; cycle lower-std (old) + build + lower-std (new) clean, no refusal; clippy -p nikaia-compiler --all-targets clean; warnings census green; packages/logic/nikaia.proofs (already modified by someone before this run) and nikaia.lock (rewritten by `nikaia test`, winnow rev) left out
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: The solver answers a bit-vector script with an adder tens of thousands of bits wide (QF_BV pspace/ndist.b) instead of overflowing the thread's stack: the Tseitin encoder, the variable walk and the model check keep stacks of their own.
Issue: complete
Friction: none
Disk freed: scratch rod package target and target/tmp4502 removed; target/nikaia-project-tests 1.1G, / 36G free, no new cache entry over 100 MB
Reviewed: dcdea438270bcc462777bde27b2c5633563850b31a7180f7d721c5fdf6592f1b
Pushed: local 4154e340a1d5843c02904ee82eed21b485f36f4f
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhegiAdeTrG2dL94YxY
