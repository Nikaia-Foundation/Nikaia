Result: partial
Files: packages/logic/src/sv_pb.nika packages/logic/nikaia.contracts packages/logic/nikaia.derived packages/logic/nikaia.lock packages/logic/nikaia.proofs
Commit: logic: a pseudo-Boolean cut is planned over the literals and written to the book only when kept
Body: pb_cut first derives the cut as integer literal coefficients (pb_plan); only a kept cut replays its steps into the SvBook and is checked there against the plan, so the 10105 failed attempts on almost3reg-l030 no longer write 465761 book entries; every kept cut stays checked (ADR-270). l030 callgrind 40.53 G -> 37.70 G Ir, same stats.
Part: #4351
Tests: nikaia test packages/logic 124 passed; PB compare at 10 s 67/77, wrong 0; QF_LIA at 10 s 578/581, wrong 0
Gate: green
Changelog: none
Reviewed: 46ad16060be2d1af3fe5b4db649636b3217a359338b38948712cc0eee6cd92bb
Pushed: local 8b9c731f4551c228673d9c8e29f750414a10f49b
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfDULz92b3pCHuS9ox
