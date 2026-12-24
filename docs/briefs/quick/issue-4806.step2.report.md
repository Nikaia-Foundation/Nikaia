Result: partial
Files: crates/nikaia-compiler/src/check_core_flow.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_flow.rs tests/compiler/tests/a_match_on_a_get_binds_its_numbers_by_value.nika tests/compiler/tests/a_match_on_a_get_binds_its_numbers_by_value.stdout
Commit: A match written on a get, a first or a last binds the numbers of its parts by value
Body: Met on the way to #4806, whose fix matches on a map's `get`: beside a `null` arm, `match m.get(k) { What::Bound(id) => f(id) }` bound `id` as the reference the read hands out (NK1343), while the same over `let w = m.get(k)` copied it. Whether the subject itself is copied out (`copied_walks`) is now settled before the arms are walked, not after.
Part: #4806
Gate: green
Changelog: A `match` written on `get`, `first()` or `last()` with a `null` arm binds a number inside a variant or a struct as the number; using it was an internal compiler error.
Reviewed: a7d4f31b647bca3cabd1982a417777ef91cca64d1a766c327c30521feaffaa79
Pushed: local f26e0ccb55a325f543a1c43ac87103a82316e7c7
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx7GuZeyoBgsidSUJk
