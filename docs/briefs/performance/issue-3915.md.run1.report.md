Result: partial: items 1 and 3 done (README, figures on aed805a6c); item 2 not built, since none of the four changes tried brings brc, 1brc or naive under hashbrown and each moves the row loop's register allocation by a different sign per workload
Files: benches/map/measure.nika benches/map/README.md
Commit: benches/map measure.nika copies std with the copy's file times and makes each project again, so no earlier variant's std is counted; benches/map README: the text-key gap per instruction, row-loop register allocation and the probe's layout, no value the compare holds left to take out
Body: measure.nika counted a stale std: `tar -x` kept the tree's file times, so cargo did not rebuild a file older than #3913's variant build and nikaia build's cargo-fresh record (digests) kept that binary; std_map brc printed "9994 stations" on the table side against 10000 on hashbrown, and the script stopped at its output compare; fixed with `tar -x -m` and a fresh project per workload, after which the figures equal d1bbddd4b's. Naive's 7.05 M: 4 a row in the row loop outside the probe (4 register moves around lines()/find(";"), a spill, the memchr pointer loaded each row, gap_of's `sub` after `lea; add` made the slot) and about 3 a compared key in the probe (`movzx; jmp` before the first bit at table.nika:302 positions(), the match's `jne; jmp` at table.nika:305), less 1.5 M of hashbrown's own; the probe loop holds the same values on both sides.
Fixes: none
Pushed: local c451cee14
Tests: measure.nika run on all seven workloads (outputs byte-identical, figures in README); four experiments in a copy of the table side's std, counted by callgrind with line tables (README table); pre-push green on each commit; table.nika unchanged, so --bounds/--asserts and iteration order are as on d1bbddd4b
Gate: green
Deviation: item 2 not built: `likely` on eq (naive -2.6 M, 1brc +5.1 M), find returning the slot's distance (naive +5.7 M, 1brc +4.8 M, brc +1.0 M), a long key's search out of line in entry (naive -1.1 M, 1brc +1.1 M, brc +10.0 M) and SetBits by NonZeroU64 (no change) were each counted and none applied
Found: none
Needs: #3912; supervisor decision whether the row loop's register allocation (4 instructions a row of naive outside the probe, in the program's lines()/find walk) is pursued further, or the text-key Done when is relaxed to the figures in benches/map/README.md
Changelog: none
Issue: wrong I7: the compare holds no more values live across the probe loop than hashbrown's (len, two words, control bytes, mask and tag vector, the same compare sequence on both); the extra instructions are row-loop register allocation outside the probe, gap_of's round trip and the probe's loop layout; broke I5: Done when asks the three under hashbrown with no measured lever behind it, only the #3913 bound
Comment: #3912 On #3915 (aed805a6c) hashbrown's `#[cold]` likely on find's eq and empty test, put into the lowered table.rs, counted naive 374,617,263 (-2.6 M) but 1brc 158,755,902 (+5.1 M): the probe loses its `movzx; jmp`, but the fold's register allocation grows by 3 instructions a row, so a branch weight alone does not close the text-key gap
Friction: measure.nika's stale std (cargo mtime freshness plus nikaia's digest-based cargo-fresh record) cost 4 turns before any figure could be trusted
Disk freed: scratch projects and target/map-measure/exp removed; target/nikaia-project-tests 1.6G, / 32G free, no new cache entries over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Needs: #3912
Supervisor: 2026-12-15: accepted; the register-allocation path is not pursued further until the branch-weight decision #3912; the branch-weight measurement is posted on #3912; #3915 stays blocked on it.
