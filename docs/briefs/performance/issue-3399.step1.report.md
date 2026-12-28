Result: partial
Files: crates/nikaia-compiler/src/bounds_proven.nika crates/nikaia-compiler/src/bounds_rules.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/bounds_proven.rs crates/nikaia-compiler/src/lowered/bounds_rules.rs crates/nikaia-compiler/src/nikaia.proofs
Commit: Bounds rules: a changed length seeks its counted names only where a capped bound names it
Body: rules_capped_grown (bounding_after_change, once per changed length) formatted `#k:LEN` and asked every fact for it for each of walk.entries numbers, even where no `capped` bound names the length and the answer is empty for certain: 130,548 calls, 27.4 M formats and 2.1 G mentions_numbered calls, 138 G of the 427 G Ir of packages/logic's `ledger panics` in a cold lower-std (callgrind, instrumentation on for that phase only, at 81fa09b65). Now it returns at once when no capped bound names the length, and asks only the facts that name the length; the result is the same. That phase is now 291 G Ir (-32 %). WALK_VERSION 7.0 -> 7.1 (y: the walk proves the same, kept walks still hold).
Changelog: A cold lower-std's ledger pass no longer seeks a loop's counted names for every changed list length: packages/logic's bounds walk does a third less work
Part: #3399
Reviewed: a81fc968ef462084d1e5d787c26321d48fa4c423b75973baa88a962c67edd2ed
Pushed: local d8483df226cfcd5c604926df60c2714dffb49fc8
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
