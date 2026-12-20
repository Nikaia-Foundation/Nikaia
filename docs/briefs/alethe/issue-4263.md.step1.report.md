Result: partial
Files: packages/logic/src/logic_meaning.nika packages/logic/src/logic_search.nika packages/logic/nikaia.contracts packages/logic/nikaia.derived packages/logic/nikaia.lock packages/logic/nikaia.proofs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/logic/lowered.rs crates/nikaia-compiler/src/lowered/logic/lowered/logic_search.rs crates/nikaia-compiler/src/lowered/logic/lowered/logic_meaning.rs
Commit: logic: what a row of the R / S checker means, lg_lin_value, lg_lin_holds and lg_branch_holds over bigint (ADR-270 D30)
Changelog: logic: logic_meaning.nika gives the truth of an LgLin bound and of a checker branch under a BigInt assignment by name (ADR-270 D30); LgChecking and its absorb are pub and sync
Part: #4263
Reviewed: 7b9604d37060ac2c834d1324bf658fd4234f683513c63574a8f7616cd1cf617d
Pushed: local e0caeaec901a1b72399ef36b23e362c898021842
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhd3qrQTQ4BjEHXdR5z
