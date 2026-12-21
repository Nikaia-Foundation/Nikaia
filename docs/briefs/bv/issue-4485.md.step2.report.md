Result: done
Files: packages/logic/src/sv_smtlib.nika packages/logic/tests/a_bv_wide_adder_is_read_on_its_own_stack.nika packages/logic/tests/a_bv_wide_adder_is_read_on_its_own_stack.stdout packages/logic/tests/smtlib/bv_pspace_ndist_b_20000.smt2 packages/logic/nikaia.contracts packages/logic/nikaia.derived crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/logic/lowered.rs crates/nikaia-compiler/src/lowered/logic/lowered/sv_smtlib.rs
Commit: solver: the SMT-LIB reader walks a term's variables on a stack of its own
Body: With a term's variable list made only when asked (the commit before), the reader gets through pspace/ndist.b.20000 (two 20 000-bit variables) in 109 MiB instead of passing 13 GB, and then overflowed the thread's stack in SvSmtReader::reads, which called itself once per gate of the blasted ripple adder (26 000 frames deep). It now walks on a Vec of its own, the same nodes into the same sets. The test reads a copy of ndist.b.20000; on the reader before this commit it ends with "thread 'main' has overflowed its stack". Measured after both commits (rod, new:cases=1099511627776, 60 s): tcas60 and tcas45 run out the 60 s at 1628 and 1713 MiB peak, bvadd_12887 at 1176 MiB, ndist.b.20000 overflows the stack in the Tseitin encoder (SvTseitin::lit/parts), so the search is the cost now, not the reader.
Fixes: #4485
Changelog: The SMT-LIB reader reads a bit-vector adder thousands of bits wide without running out of stack.
Reviewed: 147e176507368575d9f65509772475022d0df728583aec0bad283b8967abc38a
Pushed: local 89a5141b5501a2c31e62089ed1d1b1d4282a9321
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhegiAdeTrG2dL94YxY
