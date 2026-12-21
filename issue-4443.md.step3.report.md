Result: done
Files: packages/logic/src/sv_sat.nika packages/logic/nikaia.contracts packages/logic/nikaia.derived packages/logic/nikaia.proofs docs/solver-research.md
Commit: sv_sat: the assignment is one byte per literal, so lit_value is a single load
Body: `value` becomes `Vec[u8]` indexed by literal (2 true, 0 false, 1 open; Part I has no `i8`, NK1135): `lit_value(l)` is one load less one, with no sign test; `var_value`, `is_open`, `set_value`, `var_count` and `backjump` follow. The search is unchanged (same decisions and propagations); callgrind to 30,000 conflicts, `propagate_clauses` per propagated literal 271 -> 237 (bitvector), 295 -> 247 (hardware-verification), 375 -> 321 (termination-analysis), recorded in docs/solver-research.md with the figures of the resumed replacement search (#4443 item 1), which was measured and not kept: its instructions per propagation rose on two of the three files and its changed search took one package query past its case budget.
Fixes: #4443
Changelog: none
Reviewed: 516a897134ef1dc3e942c341ec034ae42bce62ce207b5a0cf908ceecfe823da4
Pushed: local 444b2a16f2b66a6925c77845c0bc3b082bc30f24
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhdt1HoerzhApEEjujc
