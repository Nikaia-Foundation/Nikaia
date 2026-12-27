Result: blocked
Files: crates/nikaia-std/src/compiler/emit_core_args.nika crates/nikaia-std/src/compiler/emit_stmt.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/emit_core_args.rs crates/nikaia-std/src/compiler/lowered/emit_stmt.rs tests/compiler/tests/a_kept_buffer_bound_to_a_nullable_name_keeps_its_hull.nika tests/compiler/tests/a_kept_buffer_bound_to_a_nullable_name_keeps_its_hull.stdout
Commit: A kept buffer bound to a nullable name keeps its hull
Body: In-area defect met on the way: `let t: String? = made(w); return cut(t)` was put in the caller's keep as a bare `&Text` and then opened with `.as_deref()` (rustc: no method `as_deref` on `&Text`). The let now binds `Some(&**t)` (emit_stmt.nika `emit_stmt_kept`), and a kept name's option is handed on as it is, without `.as_deref()` (emit_core_args.nika).
Part: #3405
Tests: new a_kept_buffer_bound_to_a_nullable_name_keeps_its_hull FAILED on the unfixed binary (NK1343 no method `as_deref` for `&Text`), ok --both-settings on HEAD; --filter kept 132 ok, --filter nullable 32 ok; lower-std fixpoint stable; pre-push incl. expectations (790) green
Gate: green
Deviation: none
Found: A struct with a mixed-text field (`EitherText<'a>`) that a local holds and the result views cannot be kept (ADR-tether-v1 D23 says it moves into the caller's keep; tether `Keep::put` takes only 'static or `Viewed` values, and buffers.nika `struct_made_by` skips `a_struct_of_views`), so the checker passes it and rustc refuses it; no decision yet on whether the keep holds such values or NK2304 refuses them. Probe `struct Doc { tag: String?, }` `fn made(w: String) -> String sync { return f"<{w}>" }` `fn cut(t: String?) -> String? sync { let s = t ?? return null; return s.strip_prefix("!") }` `fn doc(w: String) -> Doc { return Doc { tag: if w.len() > 2 { made(w) } else { w } } }` `fn first(w: String) -> String? { let d = doc(w); return cut(d.tag) }` `fn main() throws { for w in "!a;!bbb".split(";") { println(first(w) ?? "none") } }` with `nikaia run` (HEAD) gives NK1343 "cannot return value referencing local data `d.tag`"; it should print `none` twice (D23) or refuse with NK2304. A plain mixed local `let t = if w.len() > 2 { made(w) } else { w }; return cut(t)` fails the same way (traced: emit_stmt.nika kept let takes only an owned buffer)
Found: An owned `String?` call result viewed by the result is not kept: `fn made(w: String) -> String? sync { if w.len() > 2 { return f"!<{w}>" } return null }` `fn cut(t: String?) -> String? sync { let s = t ?? return null; return s.strip_prefix("!") }` `fn first(w: String) -> String? { let t = made(w); return cut(t) }` `fn main() throws { for w in "!a;!bbb".split(";") { println(first(w) ?? "none") } }` with `nikaia run` (HEAD) gives NK1343 "cannot return value referencing local variable `t`"; it should print `none` then `<bbb>` (ADR-tether-v1 D9/D23: the buffer moves into the caller's keep); suspected buffers.nika `makes_a_buffer`/`struct_made_here` (no nullable buffer), and the keep has no `Option` form (`Keep::put_viewed` takes `B: Viewed`), so no decision yet on how an optional buffer is kept
Found: A mixed-text local handed to a `String?` parameter is opened with `.as_deref()`, which `EitherText` lacks: with `made`/`cut` as above (`made -> String`, `f"<{w}>"`), `fn first(w: String) -> String? { let t = if w.len() > 2 { made(w) } else { w }; return cut(t) }` with `nikaia run` (HEAD) gives NK1343 "no method named `as_deref` found for struct `EitherText<'_>`"; the checker accepted it, so rustc must accept what it becomes (NK1343's own text); suspected emit_core_args.nika `emit_arg_opening_plain` (chooses `.as_deref()` by the parameter's type, not the argument's)
Needs: supervisor decision
Changelog: Fixed: a text kept in the caller's keep and bound to a nullable name (`let t: String? = made(w)`) is handed on as a view, no longer refused by rustc.
Issue: wrong I7: the read is seen (`nikaia check --tethers` names `first`'s result borrowed from `w`); the cause is that the keep cannot hold a struct or mixed text carrying a lifetime, not tether.nika `is_a_buffer`
Owner: none
Comment: #3405 Partial: a kept `String?` local fixed; the struct/mixed-text case needs a decision (keep values with a lifetime, or refuse with NK2304 under ADR-tether-v1 D23).
Friction: none
Disk freed: 0 (cache 1.9G, / 8.4G free of 252G, no new entry over 100 MB)
Reviewed: 1bbe4b18195bcb54a4feb346fd422e120e82feb51a60a8d9e9580eaa11f7b2ce
Pushed: local df741fa2e1d40c8d2b8ba1e40c92c6ea9f3ce8e4
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Needs: #3597, #3598, #3599
