Result: partial
Body: Attribution of speed.nika (x86-64-v3, checks off, game.nika at 34bd932a8, 2026-12-08): 203,533,893 Ir against Rust entry 1's 48,275,724 (4.22x); rebuilt with line tables, the same 203.53M, split by instruction: (1) main's byte scans for '>' and '\n', 127.1M (62.4%), 5 instructions a byte over 25.4M bytes, Rust 3.0M in memchr::find_raw_avx2; (2) reverse_complement's bookkeeping per run (two `% 61`, the mins, the run guard, the loop's vector constants), 35.8M (17.6%) over 770,833 runs; (3) the scalar tail through the 256-byte table, 19.2M (9.4%), unrolled 4x with no checks; (4) the 16-letter simd loop, 16.1M (7.9%), 25 instructions per 32 letters; (5) entry into the runs, 4.3M (2.1%). Items 2-5 make 75.4M against Rust's 44.5M in reverse_complement_left_right. The disassembly shows no bounds check, overflow check or extra copy in any hot loop, so I found no lowering, codegen or std defect to fix and committed nothing. Cost 1 is "no memchr-speed byte search on a mutable Vec[u8]" (#1877, open decision): `d.find(10, 0)` on a `Vec[u8]` is refused because `.find()` is in no declaration for `Vec`. Cost 2 comes from how speed.nika keeps its runs (it divides by 61 twice a run, where the Rust entry carries a fixed trailing_len); no form is missing for it. main.nika at the same commit counts 1,012,395,461 (20.97x).
Pushed: none
Tests: none run (no change); counts from `NIKAIA=/home/user/Nikaia/target/fast/nikaia nikaia run benches/game/game.nika -- reverse-complement` and a line-table rebuild of the same program (`CARGO_PROFILE_DEV_DEBUG=line-tables-only`, same total Ir).
Gate: green
Deviation: item 3 (count again after each fix) not done, since no fix was possible; the attribution table goes to the issue as a Comment, because builders have no GitHub.
Found: none
Needs: #1877
Changelog: none
Issue: broke I7: "which of lines(), push, match or output costs most" names main.nika's shapes, but after the retarget the target is speed.nika, which has none of them; broke I5: Done when requires a lower ratio, but the largest cost (62%) waits on the open decision #1877, which the issue names as "not this issue"
Owner: speed.nika's run bookkeeping (35.8M, 17.6%) could be cut by carrying the line offset the way the Rust entry does, but #3471 lets the program change only to remove a workaround; may a speed.nika rewrite of that be filed?
Comment: #3471 Attribution at 34bd932a8 (2026-12-08), speed.nika x86-64-v3 checks off, 203.53M Ir vs Rust entry 1 48.28M (4.22x): byte scans for '>'/'\n' in main 127.1M (62.4%; Rust memchr 3.0M; waits on #1877); per-run bookkeeping (two % 61, mins, guard) 35.8M (17.6%); scalar table tail 19.2M (9.4%); simd 16-letter loop 16.1M (7.9%); run entry 4.3M (2.1%); items 2-5 together 75.4M vs Rust's reverse_complement_left_right 44.5M. No bounds or overflow check, and no lowering defect, in any hot loop (disassembly read).
Comment: #1877 In reverse-complement speed.nika the two byte scans (`while at < data.len() && data[at] != '>' as u8`) cost 127.1M of 203.5M Ir (62.4%, 2026-12-08, 34bd932a8), against 3.0M in memchr for Rust entry 1: deciding this issue is the largest single win for #3471.
Friction: game.nika with a relative `NIKAIA=target/fast/nikaia` (as #3471's To build writes it) fails with exit 127, "target/fast/nikaia: not found", because the build runs after `cd` into the work directory; an absolute path works.
Disk freed: 21M (scratch build); target/nikaia-project-tests 2.7G, / 6.6G free, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Needs: #1877
