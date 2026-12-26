Result: done
Files: crates/nikaia-std/src/compiler/check_reads.nika crates/nikaia-std/src/compiler/lowered/check_reads.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/narrowed_enum_field_compared.nika tests/compiler/tests/narrowed_enum_field_compared.stdout
Commit: A narrowed optional field compared with a value is read through `*`
Body: Probe `enum Hold { Shared, Alone }` / `struct E { r: Hold? }` / `fn f(e: ref E) -> bool { return e.r != null && e.r == Hold::Alone }` gave rustc "can't compare `&Hold` with `Hold`" (exit 101) at develop 8942e7093; now exit 0 (ADR-382: a proved read is the `T`). Cause traced: `CheckState::a_narrowed_read_lent` (check_reads.nika) marked only a narrowed variable for the `*` of `compared_views`; a field path lent out of its option (narrowed_reads bit 4, emitted `as_ref().unwrap()` by `emit_expr_narrowed`) was skipped, the comment assuming every field read is `as_deref` text. It now marks a field with bit 4 set and not given up, written through or copied out. The issue's suspicion (emit) was close: the emitter writes the `*` from the checker's fact.
Fixes: #1951
Pushed: local ef014ee08df4e38217bf3d662311e32db87dbe67
Tests: new tests/compiler/tests/narrowed_enum_field_compared (both settings) green, failed on $NIKAIA_OLD with rustc "can't compare `&Hold` with `Hold`"; `--filter narrow` 12 passed; lower-std fixpoint stable (second build changed no lowered file)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A field of an optional enum, proved set by a test, compares with a value: `e.r != null && e.r == Hold::Alone` no longer makes rustc refuse the lowered code (#1951).
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none (project-tests cache 557M, 17G free, no new entry over 100 MB)
Reviewed: d24275c48bcb32368078b0b3385d432e327b0e566d5fe5f26e494b4f89780367
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
