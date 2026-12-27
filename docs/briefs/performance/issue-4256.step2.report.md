Result: done
Files: packages/logic/src/prover_arena.nika crates/nikaia-compiler/src/bounds_walk.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/logic/lowered.rs crates/nikaia-compiler/src/lowered/logic/lowered/prover_arena.rs crates/nikaia-compiler/src/nikaia.proofs packages/logic/nikaia.contracts packages/logic/nikaia.derived packages/logic/nikaia.lock packages/logic/nikaia.proofs
Commit: The prover's arena keeps every node's variable numbers in one list
Part: #4256
Changelog: The prover's `TermArena` holds the variable numbers of all its nodes in one list with an offset per node, not a list per node: `check` of `byteset_every_search_is_the_byte_by_byte_one.nika` makes 5.4 % fewer allocator calls (5,189,298 to 4,907,244) and 1.1 % fewer instructions; `variable_ids` hands back a run (`ref Array[i64]`).
Reviewed: ff8a10e68cb67d8249aba365068f88bef75fbc1d797a98ec39e6b9ffbb93a834
Pushed: local 064e79c42df5241d617632be40ca73771581aaf7
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
