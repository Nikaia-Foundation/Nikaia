Result: done
Files: crates/nikaia-std/src/compiler/bounds_walk.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/bounds_walk.rs crates/nikaia-std/src/compiler/nikaia.proofs
Commit: A length with no path goes only with the questions that read it
Part: #3285
Changelog: Bounds walk: the bounds of each reading of `xs[k].len()` join only the questions that name it, not every later question of the body (check --bounds of packages/logic: 159 s user with the first fix, 75 s now, 44 s before either).
Reviewed: 5a433f858a66cf74b73d299390d5e13b4c2f7023c526582ce7963f577d6e8a67
Pushed: local bc518154d82fe7554a10e95d25230a639644c9c1
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwk9ubq9teP7QCErff
