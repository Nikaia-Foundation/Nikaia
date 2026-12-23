Result: done
Files: packages/logic/src/logic_normal.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/logic/lowered.rs crates/nikaia-compiler/src/lowered/logic/lowered/logic_normal.rs packages/logic/nikaia.contracts packages/logic/nikaia.derived packages/logic/nikaia.lock packages/logic/nikaia.proofs
Commit: A question's normal form writes every fact's shape and text into one text
Part: #4256
Changelog: `lg_normal_of` writes the shape and the text of every fact into one text and sorts and deduplicates them as byte ranges of it, not as two texts per fact: `check` of `byteset_every_search_is_the_byte_by_byte_one.nika` makes 4.7 % fewer allocator calls (4,907,244 to 4,677,552).
Reviewed: 26bee30f33e5972ac42f7604128de5cc3d46e7b6407c86e494369626b879c314
Pushed: local 82f82ab2044dd2de94d871683de89c7d8f72ecb3
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
