Result: partial; left: the Done-when "five slowest SMPT files under 100 G" (now 117.9 G), whose cost lies outside sv_eliminate (about 10 G of it)
Files: packages/logic/src/sv_elim.nika packages/logic/nikaia.contracts packages/logic/nikaia.derived packages/logic/nikaia.lock packages/logic/nikaia.proofs tools/alethe/nikaia.lock
Commit: logic: equality elimination keeps its occurrence table across rounds
Part: #4285
Body: sv_eliminate builds an occurrence table (SvOcc: buckets by own and opposite key, uses, rows_of per column, a BTreeSet queue of costed pairs) once and updates in place only the rows a round touches; sv_substitute_rows substitutes only into the rows that hold the column, with lists sized up front. The decisions match the old code (unchanged step counts in the existing log tests). The 4096-round cap is now a safety cap of 64*rows+4096. Test added: a chain of 5000 equalities that answers conflict with 5000 combines.
Pushed: local 18788dee91cf453f836a0ee830394219a0a7b6a3
Tests: logic package `nikaia test` 120 passed; the new chain test fails on HEAD (output "4096 combine", expected 5000) and passes on the change. compare --timeout 10 BART-PT-030-RF-00 2026-12-20: ours 534 ms against z3 553 ms (before: 2122 ms against 580 ms). With a temporary cap that returns unknown, BART-030-RF, RwMutex-r0010w1000-RF and Referendum-1000-RC give the same answers, so no cap stop. QF_LIA 581 files, old against new: wrong 0/0, solved 505/505; new gains RwMutex-r0010w1000-RF and SharedMemory-000050-RC. The batch lost Referendum-1000-RC and nec-smt large-int_from_list-prp-53-48 to the timeout under load; alone, both solve (1.8 s against 2.5 s old, 7.8 s against 8.7 s old). Callgrind of the five slowest SMPT files (new rod, 2026-12-20): SharedMemory-000050-RF 33.9 G, RwMutex-r0010w0500-RF 38.5 G, Referendum-1000-RC 19.4 G, RwMutex-r0010w1000-RF 18.3 G, RwMutex-r0010w0500-RC 7.8 G, sum 117.9 G; sv_eliminate inclusive 8.0/1.3/0.6/0.3 G in them. BART-030-RF: 67.5 G before, 6.3 G now.
Gate: green
Deviation: none
Found: lg_contradictory_at (packages/logic/src/logic_lia.nika) costs 23.6 G self in one call on SMPT SharedMemory-PT-000050-RF-00 and 16.8 G on RwMutex-PT-r0010w0500-RF-00, the largest part of the five slowest SMPT files' 117.9 G: `valgrind --tool=callgrind target/solver-rod/<key>/solver_rod new:cases=1099511627776 target/smtlib/qflia/20220307-SMPT/SharedMemory-PT-000050-RF-00.smt2` gives "refuted", 33.9 G total, 70 % in lg_contradictory_at called once from SvTheory::check; cause unknown (suspected: its Fourier-Motzkin rounds rescan every alive bound); the issue's target needs the five under 100 G
Found: SvReplay::step (packages/logic, the certificate replay via sv_check_from) costs 10.8 G of 18.3 G on SMPT RwMutex-PT-r0010w1000-RF-00 (`solver_rod new:cases=1099511627776` on that file, "proved", callgrind 2026-12-20), with SvAssumes::assumed at 4.7 G inside it; cause unknown
Needs: supervisor decision: the 100 G target of #4285 now depends on lg_contradictory_at and the replay, not on the elimination
Changelog: The solver's equality elimination keeps its occurrence table across rounds and no longer stops after 4096 equalities: BART-PT-030-RF-00 drops from 2.1 s to 0.5 s, on a par with z3.
Issue: broke I5: the Done-when bound "five slowest SMPT files under 100 G" counts costs outside the elimination this issue changes
Owner: none
Comment: none
Friction: solver.nika `run` refuses a benchmark path outside its working directory ("is not below the directory it runs in"), so the old code's run needed the smtlib tree copied into the git-archive copy; a symlink there gives "the name leaves the root"
Disk freed: 204 MB of /tmp/issue-4285 (head copy, callgrind files); cache target/nikaia-project-tests 569M, disk 38G free of 252G, no new cache entry over 100 MB
Reviewed: 7677eeeb915b2c794786d9df0014777fa048e9368039a2a1f62fb68fdc747abc
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfDULz92b3pCHuS9ox
Supervisor: 2026-12-20: accepted the partial (BART-030-RF 2122 -> 534 ms, z3 553 ms; 0 wrong); the 100 G target moves to #4356 (lg_contradictory_at) and #4357 (the replay), which carry what this issue's elimination cannot reach
