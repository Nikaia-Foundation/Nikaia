Result: done
Files: benches/yaml/README.md packages/yaml/nikaia.contracts packages/yaml/nikaia.derived packages/yaml/nikaia.lock packages/yaml/nikaia.proofs packages/yaml/src/main.nika packages/yaml/tests/bounds.stdout packages/yaml/tests/error_kinds.nika packages/yaml/tests/error_kinds.stdout
Commit: yaml: load checks the tags and resolves plain scalars in its own walk, so documents' second walk over every node (tags_fit) is not called
Body: `documents` is now `parsed` (the grammar's stream, no walk) plus `tags_fit`; `load` calls `parsed` and runs `leaf_fits` (tags_fit's scalar part: settle a plain scalar by the core schema, else check the text against its core tag) in `Loader::resolved`, the walk it makes anyway; `documents`, `parse`, `read` unchanged. Chose this over items 1's two options: since #3196 the walk also resolves plain scalars, so it cannot be skipped for an untagged document, and a check in the scalar's action would turn InvalidTagged into a syntax error (the guard). load now fails at the first error as written: `{a: 1, a: !!int x}` gives DuplicateKey 1:8 (was InvalidTagged), `*a\n---\n!!int x` UnknownAnchor (was InvalidTagged); pinned in error_kinds. Callgrind, checks off, opt 3 + LTO, outputs identical, 2026-12-12 on 16688fe2: load large 3,861.9 to 3,809.2 M, deep 87.24 to 85.82, scalars 95.94 to 95.84, small 0.748 to 0.745; events (through Yaml::events, which never called tags_fit) large 293 fewer, others 41 fewer. No tags_fit symbol left in load on large. bounds.stdout: line numbers only.
Fixes: #3194
Tests: packages/yaml `nikaia test` (38 programs, yaml_test_suite and the InvalidTagged tests among them) green with $NIKAIA_OLD; error_kinds' new cases fail on HEAD's package (InvalidTagged before DuplicateKey/UnknownAnchor); pre-push green
Gate: green
Deviation: item 1 built neither of its two ways: the check and the core-schema resolution moved into load's own walk (Loader::resolved), since #3196 made the walk resolve plain scalars too, so it cannot be skipped for an untagged document; documents, parse and read keep the walk
Found: none
Needs: none
Changelog: yaml: `load` checks tags and resolves plain scalars in its own walk instead of a second walk over the tree (load large 1.4 % fewer instructions); its first error as written now wins over a later tag mismatch.
Issue: wrong I7: the walk no longer "does nothing but visit": since #3196 (filed after this issue) it resolves every untagged plain scalar, and events.off now streams through Yaml::events, which never called tags_fit, so only load could gain
Friction: target/fast/nikaia predated ea323aa92, so every build and test ran on $NIKAIA_OLD
Disk freed: scratch project targets (4 bench builds); target/nikaia-project-tests 4.8G, disk 6.6G free
Reviewed: 4948c8232711d33b6919a1bab2f3e783db1d25002d945ec44676fe893ea77d27
Pushed: local ec779962f095132c1fed2dab04cf68f77dd14ef8
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwSpspVvrTQMgwWNUS
Supervisor: 2026-12-12: auto-accepted (Result/Deviation as written)
