Result: done
Files: crates/nikaia/src/bounds.rs crates/nikaia/src/contracts/panics.rs crates/nikaia/src/emit/mod.rs
Commit: The ledger's panics inference proves a unit through loops, and the lowering takes that proof
Body: ADR-361 D16. panics::infer now asks bounds::proven_for_lowering (through loops, with the published contracts; the stale D10 comment and its `false` are gone). That keeps each unit's Proven together with a digest of what the walks read: the unit and the files beside it by address, the 19 CheckFacts fields bounds_proven reads, and of each ledger its signature, ensures, ensures_each, requires and from. ContractsHost::proven calls bounds::proven_taken, which takes the kept proof when the digest matches and otherwise proves the unit again. Proven derives Clone. Measured on a copy of packages/logic with target/ removed (callgrind of nikaia check src/main.nika): the lowering's second proof fell from 352.2 G to 45.1 G Ir, and the ledger's parallel first search rose from 179.9 G to 493.9 G (it now goes through loops). Total 554.5 G -> 565.0 G (+1.9 %); natively about 67 s -> 34 s, because the ledger's proof runs in parallel and the lowering's ran on one thread (timing is noisy). Standalone first search, total check: agent_script.nika 434.6 G -> 381.1 G, a_builder_calling_its_method_in_a_loop_keeps_the_length_rule.nika 269.2 G -> 201.7 G, same output.
Fixes: #2451
Tests: all 169 .bounds tests plus a_supervised_value_is_rebuilt_until_its_policy_gives_up ok (nikaia test --project tests/compiler, filtered); uncached lower-std (NIKAIA_LOWER_CACHE_SALT) on a HEAD copy with the new binary: lowered/ and std unchanged; logic's nikaia.contracts unchanged; cargo test --lib bounds:: contracts:: ok; clippy, fmt, pre-push green; no new test: no output changes, only cost
Gate: green
Deviation: the second proof is 87 % gone, not all of it: for 5 large units of logic (items 16, 20, 34, 37, 55) the emitter's facts.summaries is non-empty and the ledger's is empty, because the ledger's check pass does not compute summaries (#727), so the digest differs and those units are proved again (45.1 G)
Found: the ledger's check pass computes no facts.summaries (check_walked.nika: "The ledger's pass reports nothing", #727), so ADR-361 D16's reuse misses every unit whose lowering reads summaries; on packages/logic that is 5 of 29 units and 45.1 G Ir of a 565.0 G nikaia check (callgrind, inclusive cost of bounds::proven_taken); either the ledger pass computes the summaries, or a proof without summaries may be taken when it is a sound subset; no decision yet
Needs: none
Changelog: The lowering takes the ledger's proof of a unit: the ledger's panics inference proves through loops (ADR-361 D16), and nikaia check on packages/logic runs the bounds proof once, in parallel, instead of a second time on one thread.
Issue: ok
Owner: none
Comment: none
Friction: the first callgrind of the new binary died with the interrupted session, and the 35-minute run had to be repeated
Disk freed: scratch copies removed; target/nikaia-project-tests 1.5G, / 9.2G free, no new cache entry over 100 MB
Reviewed: f2557d1f91b757a5d8bce851328cc9a813fbe54153fbf810685df7e40fadd17f
Pushed: local 5651724e4e4399d50ff827eb6afe2bfcc29b5d5b
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Supervisor: 2026-11-21: auto-accepted (Result/Deviation as written)
