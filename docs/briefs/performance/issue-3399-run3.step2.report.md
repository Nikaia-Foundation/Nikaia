Result: done
Files: crates/nikaia-compiler/src/proofs_answers.nika crates/nikaia-compiler/src/lowered/proofs_answers.rs tests/compiler/tests/the_cheap_tier_solves_a_question_once_in_a_build.nika tests/compiler/tests/the_cheap_tier_solves_a_question_once_in_a_build.stdout
Partial: crates/nikaia-compiler/src/lowered.rs
Commit: The proofs book: a pass's workers read what the cheap tier came to in the passes before
Body: The cheap tier (ADR-prover-graph-v1 D6) is asked of each question the book holds no entry for, and its answers were kept on the asking thread only, so every pass over a package solved them again: proofs_cheap was 264 G of the 660 G Ir of packages/logic's `ledger panics` in a cold lower-std (callgrind at d07daa782). ProofsBook.cheap now holds each answer by its key, an open one among them, and a worker reads the passes before on its shelf, as it reads the entries. ProofsBook.named holds the key of each question a walk asked by the SHA-256 of its text, so one asked again is not normalised again, and ProofsBook.judged each entry checked, so it is not checked again (one that refutes is, its values being read back by name). An answer depends on its question alone (D7), so the walks ask the same questions and prove the same: 114,207 questions of packages/logic are solved, 113,921 of them different, where 229,182 were. The new counter `book.cheap.solved KEY` of NIKAIA_BOUNDS_COUNT shows them. None of it is written to a file.
Part: #3399
Changelog: A cold build solves each bounds question of the cheap tier once for all its passes, not once in each
Tests: the_cheap_tier_solves_a_question_once_in_a_build ok under both settings
Gate: green
Reviewed: e037aa1bca085d8823f1d39ceeae0c4c6d1704343c9fa72267c0d1aaabbab3f6
Pushed: local 40458dc52d2b6b90dfd069298d3482a164fb3350
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
