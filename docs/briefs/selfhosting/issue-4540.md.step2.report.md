Result: done
Files: crates/nikaia-compiler/src/emit_stmt.nika crates/nikaia-compiler/src/lowered/emit_stmt.rs crates/nikaia-compiler/src/lowered.rs tests/compiler/tests/index_read_into_a_typed_view.nika tests/compiler/tests/index_read_into_a_typed_view.stdout tests/compiler/tests/known/index_read_into_a_typed_view.nika tests/compiler/tests/known/index_read_into_a_typed_view.stdout
Commit: emit: a typed let over a list element or a field binds the view it lends
Fixes: #4540
Changelog: A `let` that writes its type over a list element or a field (`let f: String? = v[1]`, `let q: P = qs[0]`, `let s: String = r.s`) is no longer rustc's NK1343: the lowering writes the view the read lends (ADR-views-v5 D5).
Reviewed: f45431e9b454e7a597abd9971bb6384e238f11972d3d1557589aa56b5b747188
Pushed: local d9f5816d75e42843e18143da4d922b141bd5011d
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgjRw4muv7VDzhwED8
