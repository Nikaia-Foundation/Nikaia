Result: partial
Files: crates/nikaia-compiler/src/bounds_proven.nika crates/nikaia-compiler/src/bounds_walk.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/bounds_proven.rs crates/nikaia-compiler/src/lowered/bounds_walk.rs crates/nikaia-compiler/src/lowered/logic/lowered.rs crates/nikaia-compiler/src/lowered/logic/lowered/prover_arena.rs packages/logic/src/prover_arena.nika packages/logic/nikaia.contracts packages/logic/nikaia.derived packages/logic/nikaia.lock packages/logic/nikaia.proofs
Commit: Bounds walk: a question's shape and a change's touched facts read the arena's numbers, not its names
Body: In packages/logic's `ledger panics` of a cold lower-std (291 G Ir after the previous commit, callgrind at d8483df2): bounding_shape_key (24 G, 18.5 M calls) sought each variable's name in the arena's map (272 M memcmp calls); bounding_touches (20.7 G, 9.6 M calls) built a BTreeSet of a term's names per call, and bounding_in_elements made two texts and searched them for every name (9.4 G). Now the arena answers a variable node's number from the numbers it counted (TermArena::var_number, by name only for a node appended uncounted), bounding_touches reads the term's counted numbers (TermArena::counted, the same set `variables` names), and a path with no `[` is in no element at once. Each answer is the same. WALK_VERSION 7.1 -> 7.2 (y: the walk proves the same).
Changelog: The bounds walk of a cold lower-std reads a question's variables by number instead of seeking their names
Part: #3399
Reviewed: 646e71f12ebb47183cda4d736c55fa7c9551a4f38e5575c986fdedfc4b1a1720
Pushed: local 439d1143ac72bd5527c54b0f6717cbdc33a0f781
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
