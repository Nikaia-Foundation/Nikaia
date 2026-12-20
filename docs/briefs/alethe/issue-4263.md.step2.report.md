Result: partial
Files: packages/logic/src/logic_lia.nika packages/logic/src/logic_search.nika packages/logic/nikaia.contracts packages/logic/nikaia.derived packages/logic/nikaia.lock packages/logic/nikaia.proofs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/logic/lowered.rs crates/nikaia-compiler/src/lowered/logic/lowered/logic_lia.rs crates/nikaia-compiler/src/lowered/logic/lowered/logic_search.rs packages/logic-sound/src/lg_sound.nika packages/logic-sound/nikaia.contracts packages/logic-sound/nikaia.derived packages/logic-sound/nikaia.lock packages/logic-sound/nikaia.proofs
Commit: logic-sound: the Tighten, Combine and contradiction steps of the R / S checker say what they prove (ADR-270 D30)
Changelog: logic-sound: lg_sound_tighten, lg_sound_combine and lg_sound_contradiction state each R / S checker step's soundness over bigint at unproved-claims = warn, tested on the steps of four accepted certificates; logic's lg_tightened, lg_scale, lg_add, lg_why, lg_indexed and lg_replay are pub and sync (D24)
Part: #4263
Reviewed: 2a2704361e99332da3ba8cbcc278c9d1621ae5fa0cf1bcb514434093485ec794
Pushed: local e8e681099985008cc678b02025ab1ff016248d2a
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhd3qrQTQ4BjEHXdR5z
