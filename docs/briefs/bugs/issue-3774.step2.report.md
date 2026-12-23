Result: done
Files: crates/nikaia-compiler/src/check_buildtime.nika crates/nikaia-compiler/src/check_core_method.nika crates/nikaia-compiler/src/check_core_stmt.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_buildtime.rs crates/nikaia-compiler/src/lowered/check_core_method.rs crates/nikaia-compiler/src/lowered/check_core_stmt.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_map_in_a_hull_or_a_tuple_is_typed_by_its_use.nika tests/compiler/tests/a_map_in_a_hull_or_a_tuple_is_typed_by_its_use.stderr tests/compiler/tests/a_map_in_a_hull_or_a_tuple_is_typed_by_its_use.stdout tests/compiler/tests/a_map_nothing_types_in_a_hull_or_a_tuple_is_refused.nika tests/compiler/tests/a_map_nothing_types_in_a_hull_or_a_tuple_is_refused.stderr
Commit: checker: a map nothing types is NK1153 inside a hull or a tuple too
Body: ADR-285 D43 refuses such a map, and only one bound bare by a `let` was asked; `Shared(collections::HashMap())`, a tuple's part and a name taken out of a tuple reached rustc (NK1343).
Part: #3774
Tests: a_map_nothing_types_in_a_hull_or_a_tuple_is_refused (fails on $NIKAIA_OLD), a_map_in_a_hull_or_a_tuple_is_typed_by_its_use
Gate: green
Changelog: A map without types that nothing writes into is refused with NK1153 inside a `Shared`, `SharedMut`, `Locked` or a tuple too.
Reviewed: acd1797e99d6773b6b7eaf9d295db90366de207cb4e18e4f0706009f738ba5e3
Pushed: local 759aeaef5e8a593d25e41fab18e45a549233737c
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtRknhwqsENZBbw9yX
