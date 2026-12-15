Result: partial
Files: tests/compiler/tests/a_map_finds_a_text_key_of_every_length_up_to_seventeen.nika tests/compiler/tests/a_map_finds_a_text_key_of_every_length_up_to_seventeen.stdout tests/compiler/tests/a_map_finds_a_text_key_of_every_length_up_to_seventeen.stderr
Commit: A map test finds a text key of every length 0-17 and misses one changed at each byte
Body: Guards the branch-free short-key hash #3348 asks for: every length 0-17 is stored and found, a key changed at any single byte or longer by one byte is not. The hash change itself is not committed: it costs more instructions and does not reach 0.7.
Part: #3348
Tests: new test ok in both settings (passes before too: it is a guard, nothing fixed); the branch-free variant (scratchpad quarter_words.patch: four overlapping u32 reads, one TEXT_WORDS class for 4-16 bytes, all reads proven) gave the same output byte for byte, at 16 units optimized Ir/row 175.20 -> 193.72 and mispredictions 1.126 -> 1.273, safe Ir/row 178.1 -> 195.75 and mispredictions 1.13 -> 0.708
Gate: green
Deviation: steps 2-3 not committed, README rows not replaced: the measured variant breaks Done-when's "no more instructions" in both modes
Found: none
Needs: supervisor decision: Done-when cannot hold under ADR-320 D13. A 4-7 byte key needs four u32 reads (two u64 reads at 0 and len-8 would read before the start), done twice (hash and same_text), about +10 Ir a row, plus min/shift (+18.5 measured). And with the len>=8 branch gone, 1.126-0.394 = 0.73 > 0.7 at best, so the len>16 branch (0.092) must go too, which changes the long-key hash. Options: allow more instructions, allow a padded read, or drop the 0.7 goal
Changelog: none (test only)
Issue: I5 broke: "0.7 a row" and "no more instructions" are set without a reference run showing both can hold, and D13 rules out the cheap form
Comment: #3348 Split at 32e92fdbd, 16 units optimized, debug=1, callgrind --branch-sim=yes, 1M rows, mispredictions a row (1.126 total, 175.20 Ir): text_words len>=8 0.394; core num/mod.rs:959 is_ascii_digit (temperature parse) 0.261; winnow find.rs:158 mask==0 0.117; simdutf8 algorithm.rs:175 0.094; text_words len>16 0.092; brc.rs:85/86 min/max 0.063; hashbrown bitmask.rs:40 0.047; same_text n!=len 0.015. Branch-free 4-16 (4 overlapping u32 reads, proven): the hash branch goes, but mod.rs:959 rose 0.26->0.68 and mod.rs:328 0->0.15 (layout/aliasing in callgrind's predictor), so optimized went to 1.273 and 193.72 Ir; safe went to 0.708 and 195.75 Ir. A select on the loaded words (if len>=8) is turned back into a jb by LLVM (0.394 again, 183.24 Ir).
Friction: nikaia fmt rewrites all of runtime/hash.nika (1609 lines, not in fmt style), so that file cannot be formatted per change
Disk freed: 0 (cache 2.9G, disk 5.0G free of 252G, no new entry over 100 MB)
Reviewed: bf23cf3d56b1e846096391eedeb0537c6e223cbbafa409dfedcf8063e2de290b
Pushed: local cbb3d0c9d09da1bfdc2afc34099e697bb51a2a05
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Supervisor: 2026-12-06: accepted; the guard test goes in. Branch-free short-key hash dropped: it costs about 18 Ir a row in both modes, which runs against the lane's goal. A padded read is ruled out by ADR-320 D13, and the 0.7 goal cannot be reached without changing the long-key hash. #3348 is closed with the measurements.
