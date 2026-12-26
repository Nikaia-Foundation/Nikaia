Result: done
Files: crates/nikaia-compiler/src/check_core_stmt.nika crates/nikaia-compiler/src/lowered/check_core_stmt.rs crates/nikaia-compiler/src/lowered.rs tests/compiler/tests/a_typed_let_over_a_list_element_kept_is_refused.nika tests/compiler/tests/a_typed_let_over_a_list_element_kept_is_refused.stderr tests/compiler/tests/known/a_typed_let_over_a_list_element_kept_is_refused.nika tests/compiler/tests/known/a_typed_let_over_a_list_element_kept_is_refused.stderr
Commit: check: a typed let over a place is typed the view it binds, so a keeper handed it is NK1102
Fixes: #4540
Changelog: A typed `let` over a list element or a field (`let h: String = owned[0]`) is a view, as the unwritten one is: handing it to a keeper (`all.push(h)`) is refused with NK1102 and a `.clone()` help instead of passing the checker and failing in rustc (ADR-views-v5 D5).
Reviewed: 4bfb63052ff8d9b721e657b4ec4e69b4494006ed13456cbfa0194e9a6bc8c350
Pushed: local ebc369a7fa6f0c94a800e3d9d92620ac3c305221
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgjRw4muv7VDzhwED8
