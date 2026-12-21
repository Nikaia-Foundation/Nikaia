Result: partial
Files: packages/logic/src/sv_pb.nika packages/logic/src/sv_row.nika packages/logic/nikaia.contracts packages/logic/nikaia.derived packages/logic/nikaia.lock packages/logic/nikaia.proofs
Commit: logic: a pseudo-Boolean cut step reads its literals once, and a constraint implies by coefficient
Body: pb_imply reads a constraint's places by coefficient (by_coef, kept per literal place) and stops at the first its slack covers, implying in the constraint's own order; pb_asserting sums the false literals per level instead of sorting them; a plan step compacts, checks the size, counts the levels and finds the pivot in one pass without building a form; SvRowSum::total sorts its short terms in place and merges them into the long sum at once. Same search (l030 stats identical); l030 callgrind 37.70 G -> 32.89 G Ir.
Part: #4351
Tests: nikaia test packages/logic 124 passed; l030 stats identical to HEAD (18673 conflicts, 48684105 visits, 5503 cuts)
Gate: green
Changelog: none
Reviewed: 5b58fab6d1086805859dc5e3a5a02b23abc9cf4aebec4d8859b400e566ddc66e
Pushed: local e81afe2c08d7883d84fcc263338d51ce5a58ff1f
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfDULz92b3pCHuS9ox
