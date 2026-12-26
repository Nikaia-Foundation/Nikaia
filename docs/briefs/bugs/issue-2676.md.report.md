Result: partial
Pushed: none
Tests: research only, nothing committed; probe `cd packages/logic; nikaia check src/sv_simplex.nika` on 5bbe64e01 with an env-gated debug print in lowered/bounds_rules.rs (removed, file back to HEAD, target/fast rebuilt): 51 s wall, 2880 rule-check walks miss (45.9 s) and 10983 hit; SvSimplex 2003 walks 41.9 s, SvSat 577 walks 3.65 s
Gate: green
Deviation: no change built: the reuse that would pay (re-walks on changed callee reads) needs a soundness decision, and no key change can be checked against the proof figure in this run
Found: none
Needs: supervisor decision: may rules_check_once reuse a kept walk's failed set when only callee returns (rules_returns_read) changed, and in which direction (pending true->false, new or gone callee keys, below/within/at_most moved), which would spare 887 of 1003 "reads" re-walks (16.0 s of 20.3 s) on sv_simplex, all of which gave the same failed set again (2026-12-15, 5bbe64e01); no decision yet
Changelog: none
Issue: wrong I7: content keying across rounds is not the cost; SvSimplex has 1342 candidate rules in round 0, not 132 (11 batches of 128, each also given about 748 index/inner rules), is settled 15 times, and rounds 1-3 of all settles together cost about 4.7 s of 41.9 s; its misses split into reads changed 672 walks 20.25 s, key first seen 1121 walks 16.55 s, entry dropped stale 144 walks 4.48 s (fieldnew 317 drops), derived changed 66 walks 1.1 s (5bbe64e01, 2026-12-15)
Comment: #2676 Measured on 5bbe64e01 (2026-12-15), `check src/sv_simplex.nika` in packages/logic, 51 s: the cost is not cross-round reuse. Round 0 holds 1342 candidates, and the ~748 index/inner rules go to each of its 11 batches, so batch walks get 760-876 rules. Rounds 1-3 total ~4.7 s of the SvSimplex 41.9 s. Misses: "reads" 20.25 s, where 887 of 1003 re-walks (16.0 s) gave the identical failed set; their read diffs are mostly callee keys new (521) or gone (289), pending true->false (351), below/within/at_most/at_least moved. Next leads: (a) reuse across a callee-read change only where it is monotone (needs a soundness decision); (b) give the index/inner rules to round 0 once, not to each of the 11 batches (changes semantics, check against `check --bounds` on packages/logic, 3357 lines today, and the .bounds tests); (c) first-seen keys, 1121 walks 16.55 s, come from new batch compositions across the 15 settles.
Friction: lowered Rust aliases String to Text, so hand-written debug code in a lowered file needs std::string::String and std::format! (two failed builds)
Disk freed: none; target/nikaia-project-tests 2.0G, / 5.7G free of 252G, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-12-15: accepted; leads b and c filed as #3917 (ready); lead a (re-using failed sets across callee-read changes) turned down for soundness; #2676 set to blocked on #3917
