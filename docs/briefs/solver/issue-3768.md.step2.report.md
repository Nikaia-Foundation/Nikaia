Result: partial
Files: crates/nikaia-compiler/src/check_numbers4.nika crates/nikaia-compiler/src/prover_scope.nika crates/nikaia-compiler/src/prove_terms.nika crates/nikaia-compiler/src/lowered/check_numbers4.rs crates/nikaia-compiler/src/lowered/prover_scope.rs crates/nikaia-compiler/src/lowered/prove_terms.rs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/nikaia.proofs
Commit: The checker and the assert prover keep a chain of assignments to one name linear
Body: Past the bounds walk's fold, three parts still cost more per line the longer a chain of `s = s + k` grows (#3768): the checker copied an open number's whole entry (its asks and sites grow with each use) to push one item, in `add_ask`, `open_number_site` and `join_number`, and now pushes through the mutable view `get` gives (#952); the prover's `ProverScope::renamed` copied `ints` (every earlier `s#i`) to put it back after `rebind`, and now asks `rebind_keeping` to leave `ints` alone, and both test history and facts by the arena's numbers of the names a node reads (`mentions_numbered`) rather than walking each term; `property_base`, asked of every name the prover holds on every statement, tests `contains(".prop@")` before setting up a `find`. Same answers; check --bounds on the issue's probe: N=64 203.3 M -> 185.9 M, N=128 332.0 M -> 274.9 M, N=256 748.7 M -> 529.3 M.
Part: #3768
Changelog: none
Reviewed: 7b9bdef33fee7b0c65c6e9f50a45b5fba34a57b7219a33f8d6a7718bf8965f94
Pushed: local ba96ae921f16a8eeeeb037738371de2ee8c11140
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwk9ubq9teP7QCErff
