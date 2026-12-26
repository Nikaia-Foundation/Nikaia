Result: done
Files: benches/game/k-nucleotide/speed.nika benches/game/README.md tests/compiler/tests/a_map_made_with_a_capacity_counts_without_growing.nika tests/compiler/tests/a_map_made_with_a_capacity_counts_without_growing.stdout
Commit: k-nucleotide sizes each map ahead for every key it can meet: 271.5 instructions a letter, 0.93 of Rust #3
Body: `count` makes its map with `collections::HashMap(capacity: (codes.len() - k + 1).min(1 << (2 * k)))`, so it never rehashes; output byte for byte the same (game.nika checks it). callgrind via `game.nika -- k-nucleotide`: total 339.4M (was 353.8M), per letter 271.5 (was 283.0), Rust #3 293.3, ratio 0.93 (was 0.97); `reserve_rehash` no longer in the profile. The README row now says the maps are sized ahead. New test pins `HashMap(capacity:)` with a `u64` key through `entry().and_modify().or_insert()`: one allocation request; the same program with `HashMap()` prints `one request: false`.
Fixes: #4513
Pushed: local 0a64d8879a70cb984ea47e580251bfe2f27d0e81
Tests: game.nika -- k-nucleotide (output same as Rust, figures above); nikaia test --both-settings --filter a_map_made_with_a_capacity ok; pre-push green
Gate: green
Deviation: the k-nucleotide row of benches/game/README.md holds no figure (figures moved to the performance page in e709478e8), so the row now names the presizing and the figure is in Body
Found: none
Needs: none
Changelog: k-nucleotide holds room ahead in its maps: 271.5 instructions a letter of section THREE, 0.93 of Rust #3 (was 0.97).
Issue: wrong I3: *Done when* asks for the figure in the README's k-nucleotide row, but the README keeps no figures since the performance page took them
Comment: none
Friction: none
Disk freed: none (target/nikaia-project-tests 1.6G, 32G free, no new entry over 100 MB)
Reviewed: e964c7d0c44f31da825d53eb40b48f32d6980b5228d729a639c385034a770474
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Supervisor: 2026-12-21: auto-accepted (Result/Deviation as written)
