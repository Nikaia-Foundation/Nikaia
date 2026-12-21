Result: done
Files: crates/nikaia-compiler/src/bounds_proven.nika crates/nikaia-compiler/src/bounds_walk.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/bounds_proven.rs crates/nikaia-compiler/src/lowered/bounds_walk.rs crates/nikaia-compiler/src/nikaia.proofs
Commit: bounds_returns: the walked memo keys on the walk's goals, not on everything asked
Body: bounding_returns_round's `walked` memo keys on ReturnsGoals (the walk's return_params, return_scalars, return_lens, return_scaled_lens, return_tops, return_each, return_ranging, return_field, return_scale, plus wanted.each, which range_seen and related read after the walk) instead of bounding_returns_asked(wanted), which is removed; ReturnsWalked.sized is stored before the wanted.below filter, which the round already applies on every hit, so a hit under another `wanted` gives what a new walk would. The `measured` memo is left as it is: its walk takes wanted.lengths/alike/filled/listed directly as goals, so it already keys on what it sees. WALK_VERSION 10.5 -> 10.6 (y: kept walks still hold; pre-push walk-version asks a raise). Measured cold (NIKAIA_LOWER_CACHE_SALT) on lower-std at 79eb07207 plus the change, with a temporary counter at the memo: 12,180 bounds_rounds_settled walks from bounding_returns_round under the old key, 12,150 under the goals key (30 fewer). Lowered output of the cold run: only lowered/bounds_walk.rs, lowered/bounds_proven.rs and the digest in lowered.rs changed; nikaia.proofs moved one trace key (bounds_walk.nika's own text). Rust touched: none beyond lowered output.
Fixes: #4332
Tests: bounds tests (grep -l "bounds\|proven" tests/compiler/tests/*.nika, 199 programs) 199 passed on the new binary; clippy -p nikaia-compiler clean; pre-push all green (expectations 976, area-tests bounds_ prover_, walk-version, warnings); fixpoint lower-std clean
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: wrong I7: at HEAD only 30 of the old key's 12,180 walked-memo misses had unchanged goals (cold lower-std, counter at the memo), not 995; the #4306 count was of re-walks that find the same, and most of those had changed goals, which is #4331's case (keying on what is found), not this one; the 246,043 figure counts a different set of walks (#4306's commit 7c2b4ffea is not on develop), so the drop is given against my own old-key count
Owner: none
Comment: #4331 Measured under #4332 (cold lower-std at 79eb07207): keying the returns memo on the walk's goals saves only 30 of 12,180 walks; the re-walks that find the same have changed goals, so the remaining gain lies with keying on what is found (this issue).
Friction: none
Disk freed: none (target/nikaia-project-tests 2.2G, / 34G free, no new entry over 100 MB)
Reviewed: f9b9a85d5bfe45facaeef4bafc7089a45304c4bc1271cd8752f24b64bd3afd40
Pushed: local 9fd5bb6ceb9edf57f20947cfef696ad4423e6dfb
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
