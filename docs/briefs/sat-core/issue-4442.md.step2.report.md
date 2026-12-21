Result: done
Files: packages/logic/src/sv_sat.nika packages/logic/tests/xor_parity_chains_are_solved_by_gauss_jordan.stdout packages/logic/nikaia.contracts packages/logic/nikaia.derived packages/logic/nikaia.proofs
Commit: sv_sat: binary clauses in a list of their own per literal, walked first
Body: Binary clauses leave the long clauses' watch lists for `binaries: Vec[Vec[SvWatch]]`, each entry the clause and the other literal; `propagate_clauses` walks a literal's binaries before its long clauses and never reads the arena for them, and the high-bit mark (0x80000000) is gone. `watch` sorts a clause by its size, `rewatch` rebuilds both lists from the arena (#4074 relies on it). The search order changes: the in-file hint-chain test now learns x0 by hints [0 1 3 2] (the binary implies -x3 before the long clause does; sv_check accepts it), and xor_parity_chains_are_solved_by_gauss_jordan's counters move (answers unchanged).
Part: #4442
Changelog: none
Reviewed: 5ebce5c5013303cbf11fb05084a24808ad26dc32e261752e631ea5413b871be4
Pushed: local a49feede379d0a6e16a1a69dfe39c3850b979218
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhdt1HoerzhApEEjujc
