Result: done
Files: crates/nikaia-compiler/src/emit_seeds.nika crates/nikaia-compiler/src/emit_stmt.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/emit_seeds.rs crates/nikaia-compiler/src/lowered/emit_stmt.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_seeded_call_in_a_branch_takes_the_results_hasher.nika tests/compiler/tests/a_seeded_call_in_a_branch_takes_the_results_hasher.stdout
Commit: emitter: a call that makes a map in a branch takes the hasher of the result it goes into
Body: `let names = if on { some(all) } else { collections::HashSet() }` in a `pub` function, `names` then stored in the struct it returns, reached rustc (NK1343, mismatched types): the call in the branch was filled with the package's hasher, the result with the function's parameter. The emitter now follows a value into its branches: an `if`, a `match`, a block, a `??` and a `catch` (`emit_seeds_branches`), and a statement inside a branch keeps what the statement around it fills. Found on the way to the parser generator's port of `recover`.
Part: #1216
Changelog: A map or set made by a call in one branch of an `if`, a `match`, a `??` or a `catch` and handed into what a `pub` function returns builds; it was an internal compiler error (NK1343).

Reviewed: d048f5e049b1f50aa769c54d59cbca2da96c4aefc9c8759725f1cd3dc07833a7
Pushed: local 978d92dc0cde2389bea2ae279da1590ee3e42cea
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx1WsxcgRCme3g4Utf
