Result: done
Files: benches/game/fannkuch-redux/speed.nika benches/game/README.md
Commit: fannkuch-redux: speed.nika hands par_iter n (n-1) blocks instead of n
Body: Wall time within 1.1x of C gcc #6 in three `game.nika -- fannkuch-redux --time` runs (n 10, 5 rounds each): 1.043, 1.057, 1.069; 1.288 before. Causes, traced with interleaved ratios on 4 cores. (1) The split: 10 blocks on 4 cores are 3 rounds; at n 10 wall time was 1.22x C but CPU time 1.08x, at n 12, where 12 blocks divide evenly, 1.07x and 1.09x. `par_iter` shares out more items as they are, so n (n-1) blocks of (n-2)! permutations close it: n 10 1.16x -> 1.03x, n 11 1.14x -> 1.04x, both with the select below. (2) The work of one thread, 1.09x C: the select LLVM took apart, fixed in the commit before (1.09x -> 1.045x). (3) What is left, 3-5 %: the loop flips twice a turn. One flip a turn is about 1.02x C on one thread but counts 18 % more instructions (n 9 27.8M against 23.5M) and gained nothing on 4 threads, so it stays. LLVM sinking the counts' update behind the flip loop costs clang's build of the C program 10 % (off with -disable-machine-sink), but turning it off gave speed.nika nothing. Start-up at n 1: 1.50 ms against C's 1.28.
Fixes: #4534
Tests: output equal to C gcc #6 at n 0-10 except n 5, where C #6 itself prints 59 for the right 11; the x86-64 byte path through perfgate --only fannkuch (n 9, -4.0 % against the baseline, green); bench_game tests green
Deviation: none
Found: none
Needs: none
Issue: wrong I7: the comment of 2026-12-21 ruled the split out; at n 10 it costs about 12 % of the wall time, traced by comparing wall with CPU time at n 10 and n 12
Friction: `nikaia test --both-settings` refuses the `--skip` builder.md names (unexpected argument); clippy on byte-blocks with target-cpu=x86-64-v3 is red on an older line (manual_is_multiple_of, src/lib.rs:149), which no check runs
Gate: green
Changelog: fannkuch-redux: speed.nika splits its permutations finer; within 1.07x of C gcc #6 in wall time, from 1.29x
Reviewed: 9d3009b6bf32ff8650ffe52edef182da388941ce1c5639cd56522fc15dfc5988
Pushed: local 9a99f1d7c5cfcf1fa5ec57e5a4cc40ecaf73041c
Disk freed: scratch 1 copy of the sources; project-tests 3.9G, / 9.3G free
Fact: Benchmarks Game | fannkuch-redux speed.nika at x86-64-v3, n 10: 69.7 instructions a permutation (86.7 before), wall 1.04-1.07x C gcc #6 (2026-12-23, #4534); wall against CPU time per entry tells a bad split from slow threads
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
