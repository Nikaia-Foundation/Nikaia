Result: done
Files: crates/nikaia-compiler/src/bounds_proven.nika crates/nikaia-compiler/src/bounds_walk.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/bounds_proven.rs crates/nikaia-compiler/src/lowered/bounds_walk.rs crates/nikaia-compiler/src/lowered/proofs_answers.rs crates/nikaia-compiler/src/proofs_answers.nika
Commit: The proofs book keys a question asked before by its text, not its SHA-256, and the walk's one new unproved addition is gone
Body: Both red steps came from the lane's #3399 commits. unproved: 42fa814b left `defined[v] = seen + 1` (bounding_near_of) unproved, 999 against 998; it is `seen.wrapping_add(1)` under the guard already there (WALK_VERSION 35.2). perfgate check.gate (+7.06 per token 39204): 40458dc5 took a SHA-256 of every question's text for ProofsBook.named (about 25 M of its 34 M over d07daa782 on gate.frozen, where the lookup never hits); the map is keyed by the text itself, which t.trail holds already. The lookup stays: a check of assets.nika answers 813,415 questions by it and normalises 835,133. One commit for both, since LOWERED_DIGEST covers them together.
Part: #3399
Pushed: local c44c7a2fdbe97c83a4bc936588d3f1ea969087cc
Tests: scripts/unproved.nika --check current (compiler overflow 998); perfgate of the five red rows green, check.gate 1107307359, +4.20 raw, +1.10 per token; tests/compiler filters book (13), cheap_tier, bounds_ (57), walk (107), proofs, bounds_trace, locked, alethe ok; lower-std fixpoint; clippy; pre-push green with expectations (1086 tests) and walk-version
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A build takes less work to recognise a bounds question it has asked before
Issue: complete
Comment: #3399 QA 2026-12-24: ProofsBook.named is keyed by the question's text instead of its SHA-256 (the digest cost check.gate about 2 % of its instructions). packages/logic's cold `ledger panics` was not measured again; its memory holds up to 65536 texts per map.
Friction: a temporary worktree built into the shared target/ left cargo taking the worktree's nikaia-compiler for HEAD's (E0425 in contracts/panics.rs) until every source was touched
Disk freed: none; project-tests 2.0G, free on / 6.3G
Reviewed: 8cae5870095949aa3aeb8022407cef8c30a05a01ae757e55742b8e7af6c1a7f1
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
