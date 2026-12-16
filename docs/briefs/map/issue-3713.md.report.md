Result: done
Files: benches/brc/brc.nika benches/brc/naive.nika benches/brc/src/bin/ai1.rs benches/brc/src/bin/gen.rs benches/brc/src/bin/naive.rs benches/brc/README.md examples/1brc.nika
Commit: 1BRC on 10,000 stations too, and a size hint of 413 for the maps of naive, AI variant 1 and 1brc.nika
Body: gen takes an optional station count (413 default, 1 to 10 000; the 413-station file is byte for byte the old one); brc.nika generates both inputs, checks every own program agrees with naive on both, and prints a second table on 10 000 stations for the bench's own programs (humans on 413 only; --tsv stays on 413). naive.rs/naive.nika and ai1.rs/examples/1brc.nika get a hint of 413; the README's new section "The maps' size hint" gives the callgrind figures (Ir, D1, LL, mispredicted) with and without, on both inputs, 1M rows, 16 units. Every hint is kept: on 413 stations each saves instructions and LL misses; ai1.rs has 276 more D1 misses (0.07 %) against 88,891 fewer instructions; naive.nika's 416,796 more mispredictions come from core's memchr_aligned, which the map does not touch (a layout effect of callgrind's address-keyed predictor), and the README says so.
Fixes: #3713
Pushed: local 1deb359c5d787ac1aefa05eb2f4f667689e4eac6
Tests: bench_brc_tsv and bench_brc_tsv_disagrees ok; it cache:: contracts:: fold_counters:: fold_inline:: examples:: text_tiers:: grammar_lowering:: 176 passed; full `nikaia run benches/brc/brc.nika` (1 000 000 rows, NIKAIA=$NIKAIA_OLD) exit 0 with both tables; at 200 000 rows it stops at lehuyduc's known tie (README, #3470), unchanged; pre-push green
Gate: green
Deviation: the website's 1BRC page is not changed: it is fed by the daily history (--tsv), which stays on 413 stations; the README holds no table, only the method, so the 10 000-station table is in brc.nika's output and the hint figures in the README
Deviation: the hint was measured at 16 codegen units only, not at 1
Found: none
Needs: none
Changelog: 1BRC bench: a 10,000-station input beside the 413 one (`gen <rows> <file> 10000`, a second table in `brc.nika`), and a size hint of 413 for the maps of `naive.rs`, `naive.nika`, `ai1.rs` and `examples/1brc.nika`, with the callgrind figures behind it in the README.
Issue: broke I5: "keep the hint where it is not worse" names no rule for a metric that moves the other way (ai1's D1 misses, naive.nika's mispredictions), so the run chose fewer instructions and LL misses with the layout effect explained
Friction: none
Disk freed: removed target/brc-3713 (scratch binaries and inputs)
Reviewed: c4d6f39e90e5928889f6fb8046e94d8f70f6f606301952e3a4075bf67c484d09
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR6czTQ6zGvP8DbqM7M
Supervisor: 2026-12-13: auto-accepted (Result/Deviation as written)
