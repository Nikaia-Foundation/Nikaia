Result: done
Files: crates/nikaia-std/src/map.rs crates/nikaia-std/src/runtime/hash.nika crates/nikaia-std/src/runtime/lowered.rs crates/nikaia-std/src/runtime/lowered/hash.rs crates/nikaia-std/src/runtime/nikaia.proofs benches/brc/README.md tests/compiler/tests/a_keyed_map_finds_a_text_key_of_every_length_class.nika tests/compiler/tests/a_keyed_map_finds_a_text_key_of_every_length_class.stderr tests/compiler/tests/a_keyed_map_finds_a_text_key_of_every_length_class.stdout tests/compiler/tests/a_map_finds_a_text_key_of_every_length_class.nika tests/compiler/tests/a_map_finds_a_text_key_of_every_length_class.stderr tests/compiler/tests/a_map_finds_a_text_key_of_every_length_class.stdout
Commit: std's map reads a text key's words once for its hash and its compare
Body: runtime/hash.nika gains text_words (the class and the two words, read once), text_hash, same_text and same_long; map.rs's with_key! matches on the class with constant arms, each arm hashing and comparing from the same words, so the length class is dispatched once; word, half and long_eq leave map.rs; brc README rows and footnote 7 updated.
Fixes: #3346
Tests: nikaia test --std --filter hash 8 passed (new: a text key's words give its hash and its compare, lengths 0-40, hit and every one-byte miss); tests/compiler --both-settings --filter map 126 passed, incl. new a_map_finds_a_text_key_of_every_length_class (trusted) and a_keyed_map_finds_a_text_key_of_every_length_class (keyed); clippy, fmt, pre-push green; lower-std fixpoint clean
Gate: green
Deviation: the brc figures come from my script, which builds and counts 1brc.nika the way brc.sh does (1M rows, callgrind), not from brc.sh itself, which would also have built a release compiler; at 16 units: optimized 189.8->185.1, safe 191.8->189.1, overflow off 189.8->186.0; at 1 unit: 179.9->173.2, 185.0->176.2, 182.0->173.2; mispredictions 1.12-1.13, output the same byte for byte
Found:
Needs:
Changelog: std's map dispatches on a text key's length class once per lookup and compares with the words its hash read: 2.7-4.7 instructions a row fewer in 1brc.nika at 16 units, 6.7-8.8 at 1 unit.
Issue: wrong I5: the Done-when baseline 199.9/202.8 is stale, HEAD ef9668e41 counted 189.8 optimized and 191.8 safe (the README's footnote-6 rows); against HEAD the safe row at 16 units gains 2.7, not 4
Friction: a nested if in a test assert lowered to a collapsible_if clippy lint in lowered/hash.rs, which cost one rebuild cycle
Reviewed: 92a5260a4e9dbec13828e2917e8237d085a289801b8045ed62af51e2db2b30d3
Pushed: local 93b1e752d92b492f340108b55dc731fa5a35562b
Disk freed: none; target/nikaia-project-tests 2.7G, / 4.0G free of 252G; no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Supervisor: 2026-12-06: accepted; the deviation (own script that builds and counts 1brc.nika the way brc.sh does, 1M rows, callgrind, against the pinned release compiler) is the method the lane uses for brc figures; the stale Done-when baseline is noted, the gain is measured against HEAD.
