Result: done
Files: crates/nikaia-compiler/src/proofs_answers.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/proofs_answers.rs
Commit: A prover thread reads the question counters' setting once, not at every question, and check.gate is inside its 2 % again
Body: check.gate was 2.06 % over its recorded count per token (limit 2 %) on the batch's commits. `proofs_ask_as` and `proofs_cheap` read NIKAIA_BOUNDS_COUNT from the environment about 2 500 times in that check only to find it unset; `ProofsThread.counting` now holds it, read when the thread is made. The counters print as before when it is set. No count or baseline was changed.
Pushed: local afb8ee13bf297a02f04906e8ef4a31b9e1141842
Tests: perfgate --only brc.nikaia,check.gate,check.chain green (check.gate 1122020903, +1.96 % per token; was 1123153986, +2.06 %); tests/compiler the_cheap_tier_solves, a_question_not_in_the_book, a_site_is_asked_once green; lower-std at its fixpoint; clippy, fmt, pre-push green (1112 expectations)
Gate: green
Deviation: no new test, the red perfgate row is the check; check.gate is left only 0.04 % under its limit, so a merge of develop that costs the checker anything turns it red again
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: the same field on `BoundsWalk` (`counting: env::var(logic::SV_ASK_COUNT) != null`, the walk's counters guarded by it) was refused by lower-std with NK1302 "comes from outside the program" at `held[at]` (bounds_rules.nika) and `args[at]`, `found.wholes[j]` (bounds_walk.nika), so the walk's 1 500 environment reads stay; no other shape tried
Disk freed: none; target/nikaia-project-tests 5.9G, / 14G free
Reviewed: da2f80bd162858ade2d8c62d952f87d622f66b441f4bcbbdd91596e3d766e7ae
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
