Result: done
Files: crates/nikaia-std/src/simd.rs crates/nikaia-std/src/runtime/table.nika crates/nikaia-std/src/runtime/lowered/table.rs crates/nikaia-std/src/runtime/lowered.rs tests/compiler/tests/simd_positions_walk_every_lane_count.nika tests/compiler/tests/simd_positions_walk_every_lane_count.stdout
Commit: std's map: the key compare likely and a mask of 16 lanes or fewer walked in a u16, which lowers every map workload and leaves only 1brc over hashbrown
Part: #3957
Reviewed: 356fe2f42c7806c2b035a824bfc67a0e16cbc908e42e0a5066df78c9aa83c67a
Pushed: local fe81300e1210c5e85233a5abd06eade9c782cd18
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR6czTQ6zGvP8DbqM7M
