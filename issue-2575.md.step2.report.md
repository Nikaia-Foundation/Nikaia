Result: partial
Files: crates/unsafe/task-block/src/classes.rs crates/unsafe/task-block/README.md
Commit: task-block: a freed block's page header and free-list link are reached by the chunk's exposed provenance (Miri, ADR-pointers-v1 D11)
Body: Under Miri every Nikaia program that frees a small block was Undefined Behaviour in task-block's class allocator: give read the page header through the freed block's pointer (map_addr keeps the block's provenance, which covers only the bytes a Box or Vec asked for), and wrote the 8-byte free-list link through it into blocks asked for with fewer bytes. empty_page now exposes each chunk's provenance once; give takes the header with ptr::with_exposed_provenance_mut; the new linked() writes the link through the caller's pointer (a write through another one would be a foreign write to a Box still weakly protected in the function dropping it) and, under cfg(miri) only, the bytes past a block smaller than a word through the chunk's; the list holds the block by the chunk's provenance. The machine code is the same store. sh scripts/check-unsafe-crates.sh crates/unsafe/task-block/ green (tests, clippy, Miri SB and TB).
Part: #2575
Changelog: none
Reviewed: a059530fca95a18302da9e6bd4526eb6252daa737ec58d4f70c85af9a0c5a0bf
Pushed: local d87e0aff64f7c835aacee2b38ab9d66c5fd20156
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
