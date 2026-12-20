Result: partial
Files: crates/nikaia-compiler/src/bounds_rules.nika crates/nikaia-compiler/src/bounds_walk.nika crates/nikaia-compiler/src/bounds_proven.nika packages/logic/src/prover_arena.nika (+ their lowered/, nikaia.proofs, packages/logic ledgers)
Commit: Bounds rules: a changed length seeks its counted names only where a capped bound names it; Bounds walk: a question's shape and a change's touched facts read the arena's numbers, not its names
Body: Callgrind of packages/logic's `ledger panics` phase of a cold lower-std (instrumentation on for that phase only) at 81fa09b65: 428.6 G Ir. rules_capped_grown sought `#k:LEN` names among all facts for every changed length even with no capped bound on it (138 G); now it returns early (-> 291 G). bounding_shape_key looked up each variable name in the arena map (24 G), bounding_touches built a name set per call (20.7 G) and bounding_in_elements formatted two texts per name (9.4 G); now they read the arena's counted numbers (new TermArena::var_number, TermArena::counted) and skip paths without `[` (-> 254.0 G, -40.7 %). Results are the same in every case. WALK_VERSION 7.0 -> 7.2 (y twice). Wall, cold lower-std, interleaved, same sources: logic 24.7/25.0 s -> 14.9/16.5 s; std 34.5/34.9 s -> 33.3 s (second new run 61 s under load from another agent; not usable). What is left in logic's 254 G: proofs_normal (the book key of each of 132k questions) 47 G, of it lg_copy 19.7 G (logic_normal.nika); bounding_nearest 14 G of its own (suspected: per-question lists sized to every arena variable, bounds_walk.nika); SipHash of walk.answers' Vec<i64> keys 7 G; walk_key_asked hashing every package source per call 3.4 G (bounds.rs). std's phase was not profiled: callgrind of lower-std hangs in the files phase after logic's ledger (both runs sleeping, load 0), so a std profile needs NIKAIA_RUNTIME_CONFIG io-method blocking or a kill after a dump.
Fixes: none
Pushed: local d8483df22 439d1143a
Tests: pre-push green both commits (fmt, lowered-digest, derived, expectations 964, area-tests solver_ prover_ bounds_, walk-version); capped tests 5/5 --both-settings; clippy -D warnings clean; lower-std fixpoint stable after each cycle
Gate: green
Deviation: no tests/compiler test added: the change keeps every answer the same and only lowers instruction counts, so no program output fails on the unfixed tree; the cost is measured by callgrind only
Found: none
Needs: none
Changelog: A cold lower-std's bounds walk does 40 % less work on packages/logic: list lengths seek counted names only where a capped bound names them, and questions read variables by number
Issue: broke I5: the expected result is "a fifth of the instructions at 45d2736f" but gives only wall seconds for that commit, with no instruction count to check against; std's figure is not reached by the rule-walk causes the Found names (std's rule walks are about 1.5 s of 14 s per the 2026-12-15 comment)
Owner: none
Comment: #3399 Run 2026-12-19 at 81fa09b65: logic's ledger panics 428.6 G -> 254.0 G Ir (d8483df22, 439d1143a), wall 24.8 s -> about 15 s; std unchanged at about 34 s. Next in logic: proofs_normal 47 G (lg_copy 19.7 G), bounding_nearest 14 G, walk.answers SipHash 7 G, walk_key_asked source hashing 3.4 G. std's phase still needs its own profile.
Friction: walk-version needs a WALK_VERSION raise on every commit to a bounds file, including a speed-only change that proves exactly the same; that cost one extra build cycle per commit. Callgrind of a whole lower-std hangs silently in the files phase after a package's ledger: two runs lost about 50 minutes.
Disk freed: scratch copies and binaries removed; target/nikaia-project-tests 2.3G, / 23G free; new cache entry over 100 MB: rlib/af187e66… 397 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Supervisor: 2026-12-19: auto-accepted (Result/Deviation as written)
