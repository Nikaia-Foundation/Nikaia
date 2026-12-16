Result: done
Files: benches/brc/README.md
Commit: benches/brc: the 1brc.nika rows counted at winnow-grammar 3a1f20e, a fold without the zero-progress guard
Body: examples/1brc.nika built and counted as brc.nika does (1M rows, user-pool = 1, optimized, safe, overflow checks off, 1 and 16 units) at HEAD 4779a06f6 (pin 3a1f20e) and at 4425f6fbc (pin 8fdaf9c, its own binary): before 166.4/168.4/166.4 at 1 unit, 175.2/178.2/175.1 at 16 (the README's rows); after 163.9/165.8/163.9 and 176.7/179.7/176.7, mispredictions 1.13 each, output byte for byte naive's. At 1 unit one conditional branch a row fewer. At 16 units the guard's instructions are gone too (no rt.rs:1448 line in objdump -l), but the loop counts 1.5 more. README: rows 117-119, footnote 12, the safe-vs-optimized and ai2 percentages in the prose.
Fixes: #3345
Tests: none (README only); counts by a scratch copy of brc.nika's 1brc builds (callgrind --branch-sim=yes), outputs cmp'd with naive; winnow-grammar 3a1f20e holds tests/fold_test.rs a_fold_over_items_that_may_match_empty_ends; pre-push green
Gate: green
Deviation: brc.sh is gone (brc.nika replaced it); the 1brc.nika rows were counted by a script that copies brc.nika's build and count for them, not by a whole brc.nika run (humans, fast.nika not recounted)
Found: examples/1brc.nika at 16 codegen units counts 1.5 instructions a row more with the fold guard skip (winnow-grammar 3a1f20e) than without it (8fdaf9c): optimized 175.19 -> 176.66, safe 178.17 -> 179.69 (callgrind --branch-sim=yes, brc.nika's project: optimization all on / all off, opt-level 3, codegen-units 16, incremental false, trust args/files, NIKAIA_RUNTIME_CONFIG user-pool = 1, gen's 1 000 000 rows; 2026-12-08, before = 4425f6fbc with its binary target/bins/4425f6fbc772, after = 4779a06f6), while at 1 unit it saves 2.5 (166.39 -> 163.92) as it should; the guard's compare is gone from the 16-unit loop too and the hot function's conditional branches stay 19,259,024, and with debug = 1 the code charged to the gen'd brc.rs `grammar!` line rises 10.78M -> 16.56M Ir; cause unknown, suspected the 16-unit inlining or register allocation of fold_in_place_impl's loop in winnow-grammar src/rt.rs (fold_loop!), settled by an objdump diff of the parse_file_pieces_with loop of both builds
Needs: none
Changelog: none
Issue: broke I5: Done when gives absolute figures (199.9 optimized, 202.8 safe at 16 units) that commits since its filing already beat (175.1, 178.1 at the old pin), so it held without the change; at 16 units the change itself now counts 1.5 more
Friction: `join` on PATH is benches/overlap's bench binary (panics ParseIntError), not coreutils join; /usr/bin/join works
Disk freed: scratch project targets and the before copy (several GB); target/nikaia-project-tests 2.2G, / 8.9G free; no new cache entry over 100 MB
Reviewed: f72c951a7e4ed532c4708a6ec346fdc096d2d7864db81bce16b9b9a09948f755
Pushed: local 2c3f7d18cf58c4dd1af7b6b8855b273a81535459
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Supervisor: 2026-12-08: auto-accepted (Result/Deviation as written)
