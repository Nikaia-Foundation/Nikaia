Result: done
Files: crates/nikaia-std/src/compiler/check_core_stmt.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_core_stmt.rs tests/compiler/tests/nullable_element_store.nika tests/compiler/tests/nullable_element_store.stdout
Commit: checker: an element of a Vec[T?] takes a T? or null by index; only a map's slot drops the `?`
Body: check_core_stmt_assign stripped the `?` from every index target's type (meant for a map, whose index reads `V?` but whose slot holds `V`); it now strips it only where check_core_index recorded the base in facts.map_indices (new check_core_stmt_a_map_index). I10: `v[i].f = null` on a nullable field and `m[k] = null` / `m[k] = 4` on a `HashMap[String, i64?]` already worked and are pinned in the test.
Fixes: #1296
Tests: new nullable_element_store (.stdout) passes; on the unfixed binary ($S/old/nikaia) it is refused with five NK1105 (`w[0] = null`, `w[1] = n`, `w[1] = some`, `b.sides[1] = null`, `b.sides[0] = a`); 42 tests/compiler programs with NK1105/NK1162 refusals or index stores pass; lower-std fixpoint clean; clippy, fmt, pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Storing `null` or a `T?` into an element of a `Vec[T?]` by index is accepted (it was refused with NK1105); a map's slot still holds its `V`.
Issue: complete
Comment: #1283 #1296 is fixed: the `set: bool` flag in the element struct of `crates/nikaia-std/src/solver/sv_simplex.nika` written around it can be reverted to a `T?` element (I13).
Friction: none
Disk freed: none (target/nikaia-project-tests absent, 24G free, no new cache entry over 100 MB)
Reviewed: be3db8a276d34b215ac0abe8a24083a5ad96b7abfe1a3403ccc08588400d787e
Pushed: local be21f82d4277f153cdd05ea6603531465469147e
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
