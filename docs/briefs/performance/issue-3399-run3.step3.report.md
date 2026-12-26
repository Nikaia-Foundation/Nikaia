Result: done
Files: crates/nikaia-compiler/src/bounds_walk.nika crates/nikaia-compiler/src/bounds_proven.nika crates/nikaia-compiler/src/package_plan.nika crates/nikaia-compiler/src/lowered/bounds_walk.rs crates/nikaia-compiler/src/lowered/bounds_proven.rs crates/nikaia-compiler/src/lowered/package_plan.rs crates/nikaia/src/contracts/panics.rs
Partial: crates/nikaia-compiler/src/lowered.rs
Commit: Bounds walk: the ways between names are made once for the questions of one point, and a package's heaviest file is proved first
Body: bounding_nearest built the index of which fact reads which name for every question; it follows from the facts held, not from the goal, so BoundsNear keeps it for the last two points asked at (a join asks each goal of both branches in turn), under a stamp of the axioms, rule facts and names it was made from. The rows of --bounds-trace are written only where it is asked for. A package's files start by the weight of their loops (bounds_package_weight), not by their count of items, so sv_xor.nika no longer starts last and runs alone at the end. WALK_VERSION 35.0 -> 35.1 (y: the walk asks and proves the same; 485,177 questions of packages/logic before and after).
Part: #3399
Changelog: The bounds walk finds a question's nearest facts without reading every fact again for each question
Tests: the filters bounds_trace, proofs, graph, walk of tests/compiler ok
Gate: green
Reviewed: 1660ef20e08a9c65f3c7c46ac48d267c5d1a868bc000675e5a6e79583f5eb6cf
Pushed: local 42fa814b3afc0ef850a8ae8c49277d0654352863
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
