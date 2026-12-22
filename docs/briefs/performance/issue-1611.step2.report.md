Result: done
Files: benches/game/k-nucleotide/main.nika
Commit: benches/game/k-nucleotide: the sort key is a clone of the fragment, as a lambda's key must be its own
Body: Since a lambda that hands back a part of its lent item is refused (NK1104, "Refuse a lambda that hands back a part of its lent item"), k-nucleotide/main.nika's `sort_by_key fn (row) { row.0 }` no longer built and game.nika stopped there; it now writes `row.0.clone()`, as examples/k-nucleotide does.
Part: #1611
Changelog: none
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Reviewed: d101756affa99024ea101f8b2ab3a9e0c913b46f8afcc76cfd4f5668be649d03
Pushed: local c2590548bbdec3f9b23af227adbca8d89787a376
