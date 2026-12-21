Result: blocked
Files: none
Commit: none
Body: Nothing committed and nothing edited; this run only measured. Before (a3b02c91b, $NIKAIA_OLD): a copy of packages/logic without target/, `NIKAIA_NO_CACHE=1`, an empty XDG_CACHE_HOME, `nikaia check src/main.nika --unproved-checks=L`, runs one after another, bash `time`: allow user 220.7 s (real 76.9 s), warn user 239.3 s (real 81.2 s), so warn costs +8.4 % CPU. NIKAIA_WORK_LOG: allow 65 WORK lines, 43,478 walks, 107,178 asks; warn adds one closed line per file (44 files: `unproved`'s `proven(.., through_loops=false)`), +12,528 walks and +27,706 asks, and 6 `opened` lines with 2,955 walks and 7,498 asks. So the opened walk this issue removes is about 19 % of warn's extra walks and 21 % of its extra asks (about 4 s of 239 s user CPU, roughly 1.7 %). The other 81 % is the closed walk without loops, which ADR-prover-loops-v1 D10 requires ("what the checker refuses does not depend on an optimization").
Fixes: none
Pushed: none
Tests: none run (nothing changed); measurement only, figures in Body
Gate: green
Deviation: none
Found: none
Needs: supervisor decision: (1) the Done when ("warn costs at most the second bound's share more than allow") cannot hold through items 1-2 alone: 81 % of warn's extra walks on packages/logic (12,528 of 15,483, a3b02c91b) are `bounds_report.rs` `unproved`'s closed walk without loops, not the opened walk. Removing it would mean taking warn's NK1316 verdicts from the lowering's walk through loops, which goes against ADR-prover-loops-v1 D10 and needs a decision. (2) Item 1's "one question answers both bounds" needs to know which facts a proof used, but the ask callbacks (`ask_in`/`ask` closures in `bounds.rs` `proven_run`, `crate::proofs::ask_walk`) return bool. Getting that set back is new Rust outside the issue's Files and limits; the other way is asking twice (a second question only at a goal the real facts leave unproved): pick one. (3) Item 1 must also say where an opened rule's facts may be given. The opened walk gives them at the start of a body and again after each write (`rules_give` with every=false); a goal-time ask has no such state, and giving them at a goal after `self.names.push(..)` assumes a rule that is broken there. A whole parallel fact track through `bounds_walk.nika` (20k lines: shifts, joins, the 48-fact cap) is the alternative. All this to remove about 1.7 % of warn's CPU on packages/logic, a share #4221 already cut from 147 of 236 s.
Changelog: none
Issue: wrong I7: the issue says warn's extra cost is the opened second walk; the work log shows it is 19 % of warn's extra walks (2,955 of 15,483 on packages/logic, a3b02c91b), and the rest is `unproved`'s closed walk without loops (ADR-prover-loops-v1 D10); broke I5: the Done when names no figure, and "the second bound's share" is not defined, while warn already costs only +8.4 % user CPU over allow; rules-gap: item 1 leaves open how one boolean ask answers two bounds and where an opened rule's facts may be given mid-body
Owner: none
Comment: #4012 After #4221, unproved-checks = warn costs +8.4 % user CPU over allow on packages/logic cold (220.7 s to 239.3 s, a3b02c91b). Of the extra walks, 81 % are `unproved`'s closed walk without loops (ADR-prover-loops-v1 D10) and 19 % the opened walk.
Friction: none
Disk freed: scratch copies of packages/logic removed; target/nikaia-project-tests 1.2G, / 19G free of 252G, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfkyvaANYaLDjyWFkZ
