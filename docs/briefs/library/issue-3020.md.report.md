Result: done
Files: crates/nikaia-compiler/src/check_access.nika crates/nikaia-compiler/src/check_core_call.nika crates/nikaia-compiler/src/check_lookups.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_access.rs crates/nikaia-compiler/src/lowered/check_core_call.rs crates/nikaia-compiler/src/lowered/check_lookups.rs crates/nikaia-std/std.contracts docs/specification/10-nikaia-light.md docs/specification/30-nikaia-tooling.md tests/compiler/tests/an_option_a_collection_does_not_take_names_no_braces.nika tests/compiler/tests/an_option_a_collection_does_not_take_names_no_braces.stderr tests/compiler/tests/room_held_ahead_by_a_set.nika tests/compiler/tests/room_held_ahead_by_a_set.stdout
Commit: HashSet takes room ahead as a constructor option, capacity: n
Body: `collections::HashSet::new` declares the option `capacity: i64 = 0` in std.contracts; the emitter needed no change. NK1146 is asked only for a type a brace literal builds (own types, and library types with fields), by the new `a_type_with_a_literal`; for any other library type the ordinary call path refuses the option: NK1109 (`collections::BTreeSet(capacity: 8)`), NK1101, NK1171, or NK1117 for `HashMap(capacity: 8)` without its module. NK1109 for a callee with neither parameters nor options now says to leave the option out, not to pass it as a plain argument. Rust added: none by hand.
Fixes: #3020
Tests: the issue's probe prints 1; new room_held_ahead_by_a_set and an_option_a_collection_does_not_take_names_no_braces pass with --both-settings and both fail on $NIKAIA_OLD; room_held_ahead_by_the_constructor, std_contracts_hand_entries_agree_with_rust, it options_only:: and one_name:: (19) ok; clippy exit 0; second lower-std unchanged; pre-push green with expectations (1005 tests)
Gate: green
Deviation: none
Found: A brace literal of a `std` type that lists no fields passes the checker and ends in NK1343 (older than this commit; the check that should refuse it is absent). Probe, `nikaia run` on a file outside a project: `use std::collections\nfn main() throws {\n\tlet s = collections::HashSet { capacity: 8 }\n\tprintln("a")\n}` gives `error[NK1343]: Internal compiler error.` with `Rustc output: struct HashSet<_, _, _> has no field named capacity`; `use std::fs\nfn main() throws {\n\tlet s = fs::File { path: "x" }\n}` gives NK1343 with `struct CleanedSend<Opened> has no field named path`. Expected: a refusal by the checker in Nikaia's words, never NK1343 (Part III C.1). Suspected: `check_core_struct_literal` in crates/nikaia-compiler/src/check_core_places.nika, where `state.fields_of` is null for such a type and only an unqualified, undeclared name is refused (check: print `declared == null` there for the probe); a package's struct with no fields, `pkg::Empty {}`, must stay accepted.
Needs: none
Changelog: Room ahead for a set: collections::HashSet(capacity: n) asks for memory once for the first n elements, and an option a std collection does not take is no longer answered with a brace literal it does not have
Issue: complete
Friction: `nikaia test --project tests/compiler` rewrites the `toolchain` line of the tracked tests/compiler/nikaia.lock (rustc 1.97.0 to the local 1.100.1); I restored the file before the commit
Disk freed: 0; target/nikaia-project-tests 628M, / 49G free, no new cache entry over 100 MB
Reviewed: 28f19726996b2994403b2e632c0b44a24d683fb904d6647020eeddaccc9cc2ad
Pushed: local 394dcb7c0f01b7ef89d63ba57fcf0dd40509202f
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx1WsxcgRCme3g4Utf
