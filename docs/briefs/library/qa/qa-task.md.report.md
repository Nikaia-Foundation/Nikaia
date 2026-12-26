Result: done
Files: crates/nikaia-compiler/src/maps.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/maps.rs crates/nikaia-compiler/src/nikaia.proofs
Commit: maps: guard the walk for the joins' reads and sums where their values arrive
Body: `unproved.nika -- --check` was red after 886a97b441: maps.nika gained 4 unproved index reads and 3 unproved sums. Each is guarded where its value arrives; the ledger is not raised.
Pushed: local f2278f91bbedcf7753e643e407ec07a1e0d6f4f8
Tests: unproved --check compiler/src current (index 968, overflow 958); maps_a_body_makes_one_value_share_a_hasher and a_pub_struct_lends_one_of_its_two_maps_from_a_branch ok at both settings; clippy, pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Friction: none
Disk freed: tests cache 8.6G, 12G free
Reviewed: ca538650f270e939487deea6049bf3509e9501c6a5bfae60be5008a32a0be2d4
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx1WsxcgRCme3g4Utf
