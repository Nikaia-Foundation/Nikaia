Result: done
Files: none
Commit: none
Body: Measured before building: on 2547bf76a a cold `NIKAIA_FRESH_WALKS=1 nikaia build` of a copy of packages/logic (fresh NIKAIA_CACHE_DIR and XDG_CACHE_HOME, no target/) takes 33.6 s whole, cargo included; `bounds::found` per file, timed with a temporary Instant print in bounds.rs (since reverted, binary rebuilt from HEAD), is at most 3.2 s (sv_simplex.nika, 76 items), next 2.7 s, 1.1 s, 1.0 s, every other file under 1 s. The issue measured 54 s. The lane's commits since then (rule candidates read off what the program asks, rules from the book a18b34a38, #4010, #4011) bring it under the 18 s target on one core, so no parallel walk was built. The written nikaia.proofs is byte-identical to the committed one.
Fixes: none
Pushed: none
Tests: no code changed; fresh-walk build of packages/logic: 33.6 s, max found walk 3.2 s, nikaia.proofs unchanged (diff -q)
Gate: green
Deviation: To build items 2 and 3 (parallel bodies in bounds_returns and bounds_fields) not built: the found walk of sv_simplex.nika already takes 3.2 s, below the Done-when bound of 18 s, and its added Rust and the order-preserving merge of the shared rule caches buy nothing now
Found: none
Needs: none
Changelog: none
Issue: wrong I5: the 54 s figure (5e843315) is stale; on 2547bf76a the cold found walk of sv_simplex.nika is 3.2 s, so Done when holds with no change and the issue can be closed
Owner: none
Comment: #3974 Measured on 2547bf76a: cold `NIKAIA_FRESH_WALKS=1 nikaia build` of a copy of packages/logic (fresh NIKAIA_CACHE_DIR and XDG_CACHE_HOME, no target/) takes 33.6 s in all; `bounds::found` of sv_simplex.nika takes 3.2 s (Instant around found_walked), every other file at most 2.7 s, and nikaia.proofs is byte-identical. That is under a third of 54 s without parallel walks, so Done when holds and no commit is needed; close it. The remaining structural cost is #4012.
Friction: none
Disk freed: scratch copy of packages/logic removed; target/nikaia-project-tests 447M, / 49G free; no new cache entries over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfkyvaANYaLDjyWFkZ
Supervisor: 2026-12-18: accepted; Done when holds without a commit, #3974 closed
