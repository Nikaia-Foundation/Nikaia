Result: done
Files: crates/nikaia-std/src/compiler/emit_function.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/emit_function.rs crates/nikaia-std/src/compiler/nikaia.proofs tests/compiler/tests/a_method_hands_back_a_view_of_what_self_views.nika tests/compiler/tests/a_method_hands_back_a_view_of_what_self_views.stdout
Commit: emit: a method's view of what self's view fields view is over the impl's 'a
Body: Reproduced on develop e3e89b908 with a Cursor/Lines method `fn next_item(mut self) -> String?` handing back a view of its view field: lowered `fn next_item(&mut self) -> Option<&str>`, and `let a = c.next_item() ?? ""; let b = c.next_item() ?? ""` gave NK1343 "cannot borrow `c` as mutable more than once at a time" (the checker accepted it; NK1343 calls it a bug). Cause traced: emit_function.nika `emit_function` computes `inner_views` (#948, a `mut c: Cursor` result over `'a`) only for free functions (`receiver == null`, elided lifetimes); a method under `impl<'a>` (EmitLifetimes::Inner) kept the elided result. Fix: new `self_views` there: a lent or mut receiver, no other view-carrying argument, no keep, not a trait's method, and `emit_lends_own_text` of `self` false (text self owns stays a borrow of self, #3183) gives result EmitLifetimes::Named (`Option<&'a str>`); helper `emit_struct_named`. Probe now prints `[a][b]`; `own_part(&self) -> &str` on an owned field is unchanged.
Fixes: #3363
Pushed: local f260cac6f751942e9ec956607b86e743fa2590a5
Tests: new tests/compiler/tests/a_method_hands_back_a_view_of_what_self_views (both settings) green, fails on $NIKAIA_OLD with NK1343 at the second next_item, the peek and the second next; nikaia test --filter method 99 passed, --filter view 355 passed; a_mut_struct_parameter_hands_out_a_view_of_its_text, a_pull_parser_holds_a_text_read_at_run_time, text_given_to_a_ref_string_field_is_lent green; lower-std fixpoint stable (only emit_function.rs and lowered.rs change); clippy, cargo fmt, pre-push green (badges stale, the driver's)
Gate: green
Deviation: none
Found: a `mut` struct parameter whose view field is replaced by a cut of itself is refused as if the cut viewed the struct: `struct Lines { rest: String }` + `fn next(mut l: Lines) -> String? { if l.rest.is_empty() { return null }; let r = l.rest; let m = r.find("\n") ?? return null; let line = r.before(m.start); l.rest = r.after(m.end); return line }` with `main` building the text with `push_str` (one statement per line) gives NK2305 "`l` is changed here, but `line` may point into its data" at `l.rest = r.after(m.end)`, though `line` views the text `r` views, not `l` (ADR-text-representation-v2 D21: a view of a view field views what the field views); the same method body `fn next(mut self)` with `let r = self.rest` is accepted and runs `[a][b]`, while writing `self.rest.before(..)` / `self.rest = self.rest.after(..)` directly draws the same NK2305 on `self`; suspected: the NK2305 view-change walk (which pass emits NK2305 is unknown, check: `scripts/where.nika -- NK2305`) treats a field read of a `mut` parameter as a view of the parameter
Needs: none
Changelog: A method that hands back a view of the text its struct's view field views is now written over the struct's lifetime, so calling it again while the first view is in use compiles (#3363).
Issue: broke I5: the Found's probe named "the `Lines` above" from another run without its definition, so the probe was rebuilt from scratch
Owner: none
Comment: none
Friction: none
Disk freed: none (cache 1.5G, 7.9G free, no new entry over 100 MB)
Reviewed: bc83cc1d9073a7261ce6b5eee86a8a943d3b8ba512e40f36286b5e9ca8b67b65
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
