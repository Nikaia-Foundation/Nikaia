Result: done
Files: packages/logic/src/sv_sat.nika packages/logic/tests/sat_core_watches_one_list_per_literal.nika packages/logic/tests/sat_core_watches_one_list_per_literal.stdout packages/logic/nikaia.contracts packages/logic/nikaia.derived packages/logic/nikaia.proofs
Commit: sv_sat: one watch list per literal, each entry the clause and its blocker (SvWatch)
Body: The SAT core's two parallel lists `watch_clause` and `watch_blocker` become one `watches: Vec[Vec[SvWatch]]`, `SvWatch { clause: u32, blocker: u32 }` a Copy struct: the lowered `propagate_clauses` reads an entry in one load with no clone. `watch`, `propagate_clauses` and `rewatch` change with it; the search is the same step for step (the in-file tests' counters unchanged). New test sat_core_watches_one_list_per_literal: planted sat instances of binary and ternary clauses (model verified), pigeonholes and a binary conflict on a literal long clauses watch (unsat, checked by sv_check).
Part: #4442
Changelog: none
Reviewed: f96e64b7c76428966135271c675ca64a5cbed4e442d921bb0e6000ae2f1f4ffd
Pushed: local 41f69c591352112512ca98b0b9cf4f7312647274
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhdt1HoerzhApEEjujc
