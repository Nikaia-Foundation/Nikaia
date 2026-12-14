Result: partial
Files: crates/nikaia-std/src/runtime/table.nika crates/nikaia-std/src/runtime/lowered/table.rs crates/nikaia-std/src/runtime/lowered.rs crates/nikaia-std/src/runtime/nikaia.proofs crates/nikaia-std/src/lib.rs tests/compiler/tests/a_map_drained_and_iterated_by_value_drops_each_pair_once.nika tests/compiler/tests/a_map_drained_and_iterated_by_value_drops_each_pair_once.stderr tests/compiler/tests/a_map_drained_and_iterated_by_value_drops_each_pair_once.stdout tests/compiler/tests/a_map_grows_shrinks_and_rehashes_in_place.nika tests/compiler/tests/a_map_grows_shrinks_and_rehashes_in_place.stderr tests/compiler/tests/a_map_grows_shrinks_and_rehashes_in_place.stdout
Commit: std's map table in Nikaia, runtime/table.nika, not yet under the map
Body: hashbrown 0.17.1's RawTable ported from benches/map/reference.nika into std, generic over the element with each lookup taking a hash and an equality and each growth a hasher, as HashTable does: find, find_or_insert_index (reserve first, as HashTable::entry), insert_at, insert (insert_unique), remove_at (erase rule with Mask.last()), move_out, reserve, shrink_to, clear, clear_no_drop, free, free_no_drop, copy (control bytes and growth_left copied, each element cloned in place), a cursor in bucket order, capacity_to_buckets with hashbrown's minimum per slot size, and allocation_size exact to the raw::alloc request (ADR-327 D9). map.rs does not use it yet: on it, every workload counts more than 5 % more instructions (#3754's stop rule). Two tests pin today's map: the order of iteration through growth, churn with in-place rehash, retain, clear and copies, and one drop per value; their expected output is hashbrown's, and both pass unchanged on the table too. lib.rs allows the lints the lowered table draws on the runtime module.
Part: #3754
Changelog: none
Reviewed: ffabcb8a965aac6008c30d7548ccefb2362194c3d915cbb391af5b30aba8a49e
Pushed: local f93cdfc1c90ffd0655d16e4cdabaab13e667f641
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR6czTQ6zGvP8DbqM7M
