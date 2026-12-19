Result: partial
Files: crates/nikaia-compiler/src/bounds_walk.nika crates/nikaia-compiler/src/lowered/bounds_walk.rs crates/nikaia-compiler/src/lowered.rs tests/compiler/tests/bounds_sum_chain.nika tests/compiler/tests/bounds_sum_chain.stdout benches/lowering/nikaia.proofs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia-std/src/runtime/nikaia.proofs packages/json/nikaia.proofs packages/logic/nikaia.proofs packages/yaml/nikaia.proofs tests/compiler/nikaia.proofs tests/language/nikaia.proofs tests/page-examples/nikaia.proofs
Commit: The bounds walk collects the sums of a shifted fact, so a chain of additions keeps it one size
Body: `s = s + k` shifted every fact over `s` by substituting `s - k` for `s`, so after N lines the fact was `s - (0 + k - 0) - ... == 0` with N parts, and each overflow question carried, copied, made linear and wrote out a term as long as the chain (#3768). `bounding_shift` now writes each side of a shifted comparison (under `&&`, `||`, `!` too) again with each part once where a part repeats or two constants stand (`s - 63 * k == 0`), the same fact; a side already that small keeps its node. check --bounds on the issue's probe at N=256: 1270.5 M -> 748.7 M instructions. Rows of check --bounds on scripts/drive.nika and scripts/gate.nika unchanged; the ledgers refreshed for the questions whose text the fold changed.
Part: #3768
Changelog: none
Reviewed: d1069c366c2dd342ab236be6d9a12396d6606e967d4284fcfcdfc67451653013
Pushed: local fcc47a1bbb7f0a09c0b1814f6993de4b561bf9ef
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwk9ubq9teP7QCErff
