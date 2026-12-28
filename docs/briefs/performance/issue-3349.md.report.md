Result: done
Files: Cargo.toml crates/unsafe/task-block/Cargo.toml Cargo.lock benches/brc/README.md
Commit: winnow-grammar pinned at 61266af: a cut's stash work hands no pointer into the input to a call, so par_fold keeps the parse position in registers
Body: Settling check: 1brc.nika without the cut in MEASUREMENT counted 180.9 instructions a row against 197.8 with it (16 units, one thread, same output). The loop-top loads of the position (0x110/0x118 of the input) were gone without the cut. Cause, traced in the disassembly: commit's growing Vec push and cut_end_merge are out-of-line calls that got a pointer derived from the input, so LLVM reloaded the position on every item. winnow-grammar f809609, 3733a4c and 61266af (branch claude/fold-position-local) fix it. commit writes the slot itself when the stash has room and grows cold on the stash moved out of the context. cut_end pops the leading Nones inline and merges cold on moved-out locals. brc.sh at 16 units: optimized 197.8 -> 189.8, safe 202.8 -> 191.8; at 1 unit 191.7 -> 179.9 and 196.9 -> 185.0; same output.
Fixes: #3349
Tests: winnow-grammar cargo test --workspace all pass and clippy -D warnings is clean. benches/brc/brc.sh exit 0, outputs compared. One-thread callgrind on 1M rows: 197.8 -> 189.8, cmp identical. cargo build --profile fast passes. scripts/compare-perf.sh 2909ed06 61266af exits 1: cut_profile stmts_cut is +0.05 % (16 units) and +0.14 % (1 unit), grouped_cut +0.05 % and +0.33 %. Every other case is equal or a layout shift.
Gate: green
Deviation: compare-perf.sh still exits 1 on two cut_profile cases, +0.05 % to +0.33 %, about 1 to 7 instructions an item. A disassembly diff of grouped_cut shows register-allocation shifts (constants rematerialized, one more spill), while the same function loses four input reloads. Variants tried: an inline push with a moved-out grow (195.9 a row in 1brc); the original cut_end loop with only the merge on locals (200.8 a row, cut_profile no better); grow by value (16 units equal, 1 unit still +0.33 %, 1brc 191.7). The commit's first form had cost cut_profile 2 to 4 %.
Found:
Needs:
Changelog: Grammar runtime: a cut no longer makes a par_fold reload the parse position for every item. examples/1brc.nika runs 189.8 instructions a row optimized and 191.8 safe at 16 units, down from 197.8 and 202.8 (#3349).
Issue: complete
Owner:
Comment: #3349 Settling check: without the cut, 180.9 a row against 197.8 with it (16 units, one thread, same output), and the position loads leave the loop. Traced: commit's growing push and cut_end_merge got a pointer into the input. Fix: winnow-grammar claude/fold-position-local 61266af, not merged to its main yet. Nikaia pins that branch commit. brc.sh: 189.8 optimized, 191.8 safe at 16 units.
Friction: the disk filled up during compare-perf.sh: the winnow-grammar worktree's target/debug from cargo test was 4.6 GB. Removing it cost one compare-perf rerun.
Disk freed: about 6.4 GB (winnow-grammar worktrees and their targets, exp/target, /tmp/brc-bench); target/nikaia-project-tests 2.5G, no new entry over 100 MB; / 5.1G free of 252G (87 %)
Reviewed: d5a9441cc924a2929edcabc9d69d058a8ae01050eae942959f4e26e2e084c3fb
Pushed: local 7f853d6d7f4f85c675245d115dbfc6476d601fc5
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Supervisor: accepted 2026-12-06; the cut_profile +0.05 to +0.33 % is accepted against -8 a row in 1brc; 61266af is off winnow-grammar main (#61 and #62 merged there meanwhile), so the branch is merged with main (09c03ec), measured and goes to a PR, and Nikaia is pinned at the main commit after its merge
