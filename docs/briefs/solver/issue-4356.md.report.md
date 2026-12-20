Result: done
Files: packages/logic/src/logic_lia.nika packages/logic/nikaia.contracts packages/logic/nikaia.derived packages/logic/nikaia.lock packages/logic/nikaia.proofs packages/logic/tests/a_chain_of_bounds_is_refuted_reading_only_its_variables.nika packages/logic/tests/a_chain_of_bounds_is_refuted_reading_only_its_variables.stdout
Commit: logic: Fourier-Motzkin sorts with sort_by and reads only the eliminated variable's bounds, through an index by variable
Body: Counts (2026-12-20, d07a0dfef): SharedMemory-000050-RF 477 rounds, 6.67 M live bounds summed, 589 M insertion-sort moves in lg_sorted_places; RwMutex-r0010w0500-RF 7050 rounds, 6.67 M live, 464 M moves. lg_sorted_places now uses the stable sort_by (same order); lg_contradictory_in keeps LgNow (alive flags, a form -> place map for the dedup, per-rank occurrence lists and up/down counts), so a round reads only the bounds on the rank it eliminates. Answers and certificates unchanged. A second commit fixes the emitter defect met on the way: `t.occ[form[at]].push(p)` lowered `form[at]` as `proven::slot(&mut form, ..)` (rustc NK1343).
Fixes: #4356
Pushed: local ed6eeac1759cb480d57e6318b9584eaab73a89e4
Tests: callgrind rod new:cases=1099511627776 (2026-12-20): SharedMemory-000050-RF 33.9 G -> 8.41 G, lg_contradictory 23.6 G -> 0.29 G self (0.98 G incl); RwMutex-r0010w0500-RF 38.5 -> 24.33 G; Referendum-1000-RC 19.4 -> 18.71; RwMutex-r0010w1000-RF 18.3 -> 8.35; RwMutex-r0010w0500-RC 7.8 -> 4.27; five total 117.9 -> 64.1 G. QF_LIA 581 files --timeout 10, old vs new: same answer on every file, 507/507 solved, wrong 0/0. logic package (pin 011d800b) 123 passed; new chain test prints "bounds read 228" and fails on the unfixed code (NK1171, no lg_bounds_read). Compiler test an_index_read_inside_a_place_index_is_a_value both settings green, NK1343 before; clippy green.
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Fourier-Motzkin check reads only the bounds of the variable it eliminates | The integer Fourier-Motzkin check sorts its bounds in n log n and indexes them by variable, so each round reads only the bounds on the variable it eliminates; SharedMemory-PT-000050-RF falls from 33.9 G to 8.4 G instructions, the five slowest SMPT files from 117.9 G to 64.1 G.
Issue: wrong I7: rescans were only part of the cost; the counts show the insertion sort in lg_sorted_places (589 M moves on SharedMemory) dominated, and the sort fix alone left lg_contradictory_at at 6.57 G self, so both were built
Owner: none
Comment: none
Friction: the compiler's lowered/logic copy lags packages/logic (pin workflow), so the emitter fix's lower-std regenerated 13 logic files of other commits and commit.nika requires lowered.rs with them. Fact: Solver | 2026-12-20 ed6eeac17: five slowest SMPT 64.1 G (SharedMemory-000050-RF 8.41, RwMutex-r0010w0500-RF 24.33, Referendum-1000-RC 18.71, RwMutex-r0010w1000-RF 8.35, RwMutex-r0010w0500-RC 4.27); top cost now SvSimplex pivot and sv_eliminate
Disk freed: none (project-tests cache 569M, / 36G free, no new entry over 100 MB); second commit ba95fdba1 (emitter fix, after ed6eeac17)
Reviewed: ff7ac624289912de3fe195e15aea43ec0bd914fe5cbcd67293a90ee4bf9dc684
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfDULz92b3pCHuS9ox
