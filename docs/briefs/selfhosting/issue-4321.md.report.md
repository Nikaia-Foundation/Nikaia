Result: done
Files: crates/nikaia-compiler/src/check_binds.nika crates/nikaia-compiler/src/lowered/check_binds.rs crates/nikaia-compiler/src/lowered/keeps.rs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/known/a_lambdas_tuple_pattern_over_a_maps_keys_copies_its_number_parts.nika tests/compiler/tests/known/a_lambdas_tuple_pattern_over_a_maps_keys_copies_its_number_parts.stdout tests/compiler/tests/a_lambdas_tuple_pattern_over_a_maps_keys_copies_its_number_parts.nika tests/compiler/tests/a_lambdas_tuple_pattern_over_a_maps_keys_copies_its_number_parts.stdout
Commit: A map's keys() and values() lend their items, so a lambda's tuple pattern over them copies its number parts
Body: check_binds.nika a_walk_that_lends: open_walk_variable names no item for a receiver of two type parameters (BTreeMap[K, V], HashMap[K, V]), so keys()/values() (Seq[ref K], Seq[ref V]) never entered lent_walks, the lambda's tuple was not lent, copied_tuple_parts stayed empty and `let (key, _) = __nikaia_tuple` handed &i64 to collect (rustc NK1343). Now such a walk lends where its item is a view of one of the receiver's type parameters (binds_a_receiver_parameter). keeps.rs relowers one comparison as AsRef (same meaning). Probe: BTreeMap[(i64, bool), String] keys().map(fn((key, _)) { return key }).collect() into BTreeSet[i64] printed NK1343 on HEAD 08289893e, prints 1 3 now; HashMap keys, values() with a tuple and a for over keys() also covered.
Fixes: #4321
Changelog: A lambda with a tuple pattern over a map's keys() or values() reads its number parts out as numbers (#4321)
Reviewed: bd9853c352e6b08d339e34dcda406ab203a966b6e0bec4aa94f582d526df9b31
Pushed: local dfb9cefc2d777690d4d9fd2bdd1fd43f0d7a1cfc
Tests: issue probe and the 4-shape matrix (BTreeMap/HashMap keys, values() tuple, for over keys()) print the expected output on the new binary, NK1343 on HEAD 08289893e; nikaia test --known moved the known defect into tests/ ("no known defect left names #4321"); --both-settings filters tuple 112, keys 10, lambda 101, values 18 all ok; clippy -p nikaia-compiler clean; lower-std fixpoint stable; pre-push expectations red on let_moved_read_again and a_moving_field_taken_out_of_a_parameter_still_keeps_it, both red on $NIKAIA_OLD too (develop, not this change)
Gate: green
Deviation: none
Found: none
Needs: none
Issue: complete
Comment: none
Friction: none
Disk freed: none; target/nikaia-project-tests 2.3G, / 27G free, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgjRw4muv7VDzhwED8
