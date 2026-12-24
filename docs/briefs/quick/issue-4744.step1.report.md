Result: done
Files: crates/nikaia-compiler/src/check_core_stmt.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_stmt.rs tests/compiler/tests/a_let_mut_over_a_cut_of_bytes_owns_it.nika tests/compiler/tests/a_let_mut_over_a_cut_of_bytes_owns_it.stdout
Commit: A let mut over a cut of bytes owns the Bytes it keeps
Body: Cause: a `let mut` over a cut of bytes keeps the cut, so the checker put it into `kept_text_bytes` (a `Bytes` of its own below) and then into `lent_lets` too (a `let` over a place is a view), and the name was lowered to `&Bytes::from(..)`. Every value assigned later is a `Bytes`, so rustc refused it, with or without `.clone()`. Such a `let mut` is no longer lent: the name owns what it holds. With it, handing the name back or pushing it into a list is no longer refused as a view (NK1131).
Fixes: #4744
Changelog: Fixed: a `let mut` bound to a cut of a `Bytes`, `let mut id = b[0..<0]`, holds a `Bytes` of its own, so another cut or a copy can be assigned to it, and it can be returned or stored. An assignment ended in an internal compiler error (NK1343), a return was refused (NK1131).
Reviewed: 73a7bfeb9c09da4466c0f093728f22f38b5531fa96115c984710bd8af916c4ed
Pushed: local eeeb94597a4a2c68793746afa75ed885c0bdaaff
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx7GuZeyoBgsidSUJk
