Result: partial
Files: packages/logic/src/sv_pb.nika packages/logic/nikaia.contracts packages/logic/nikaia.derived packages/logic/nikaia.lock packages/logic/nikaia.proofs
Commit: logic: a pseudo-Boolean watch keeps its coefficient beside it
Body: watch_c holds each watch's coefficient next to the watch, so pb_propagate and pb_backjump adjust the slack without reading the constraint's literal places. Same search (l030 stats identical); l030 callgrind 32.89 G -> 32.22 G Ir.
Part: #4351
Tests: nikaia test packages/logic 124 passed; l030 stats identical to HEAD (18673 conflicts, 48684105 visits, 5503 cuts)
Gate: green
Changelog: none
Reviewed: c11ef4e484eefc551dd7ee3d5c6282cb8f687d2098c84fcc8d08d3935c37805f
Pushed: local 0b78f9498b8344e3ac4f694c00ab8771fd854976
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfDULz92b3pCHuS9ox
