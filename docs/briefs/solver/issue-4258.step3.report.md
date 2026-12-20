Result: done
Files: packages/logic/src/logic_alethe.nika packages/logic/nikaia.contracts packages/logic/nikaia.derived packages/logic/nikaia.proofs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/logic/lowered.rs crates/nikaia-compiler/src/lowered/logic/lowered/logic_alethe.rs
Commit: logic: lg_alethe_write and its search by choices removed; lg_alethe_of replaces it
Part: #4258
Changelog: `lg_alethe_write`, which solved a question again by choosing literals clause by clause, is removed with its own helpers; `lg_alethe_of` translates the certificate the compiler trusts instead.
Reviewed: 55b9d03f3ded6792b3d6396098480c87c416d9e432af5764e835a79ed05e2133
Pushed: local e1da614dab3faab68b3391f23c1fee243f3663f8
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfDULz92b3pCHuS9ox
