Result: partial
Files: packages/logic/src/logic_alethe.nika packages/logic/nikaia.contracts packages/logic/nikaia.derived crates/nikaia-compiler/src/lowered/logic/lowered/logic_alethe.rs crates/nikaia-compiler/src/lowered/logic/lowered.rs crates/nikaia-compiler/src/lowered.rs
Commit: logic: the Alethe writer that solved a query again goes (lg_alethe_write)
Part: #4258
Changelog: `lg_alethe_write`, which solved a query again rather than exporting the certificate the compiler trusts, and the helpers only it used are removed; `lg_alethe_of` is the export.
Reviewed: 15081054bd01c696732f3a59bf1a9ab02fa232c8cb61faf08a81a09c4bde9312
Pushed: local da9420b3abc5acc0fe911296a348737f929767a5
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhd3qrQTQ4BjEHXdR5z
