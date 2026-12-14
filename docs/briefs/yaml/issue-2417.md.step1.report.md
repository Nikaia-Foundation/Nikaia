Result: partial
Files: packages/yaml/src/main.nika benches/lowering/src/main.nika packages/yaml/nikaia.contracts packages/yaml/nikaia.derived packages/yaml/nikaia.lock packages/yaml/tests/bounds.stdout benches/lowering/nikaia.contracts benches/lowering/nikaia.derived benches/lowering/nikaia.lock
Commit: yaml: text() hands back a double-quoted scalar's decoded value as the scalar holds it, not a copy
Body: `text()` returned `s.value.clone()` for a double-quoted scalar; it now returns `s.value`, so its result keeps `s` (contract `keep s`). callgrind, checks off, same compiler, outputs byte-identical (before -> after Ir): load small 746,491 -> 746,261, deep 85,897,012 -> 85,897,034, scalars 99,078,855 -> 98,979,526, large 3,928,197,675 -> 3,923,656,073; events (does not call text()) small +40, deep +68, scalars +36, large -1,033, the increases all in libc's startup strcmp/strncmp (binary layout), no yaml function. bounds.stdout re-recorded: the comment shifts its lines by one, and HEAD already proves 83 operations, not the recorded 81 (4138 and 4158 proved).
Changelog: yaml: `text()` lends a double-quoted scalar's decoded value from the scalar instead of copying it; its result now keeps the scalar (breaking for a caller that drops the scalar first).
Part: #2417
Reviewed: d5d42e52bf5085481c6d71ad7cd2b1bcbcc1e11d481ccedc78b5922613d7db15
Pushed: local d353fcb9f856dd8d989d1f053bd17bf89c83ff2b
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwSpspVvrTQMgwWNUS
