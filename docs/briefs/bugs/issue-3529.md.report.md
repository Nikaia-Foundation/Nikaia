Result: done
Files: crates/nikaia-compiler/src/check_core_method.nika crates/nikaia-compiler/src/view_changes.nika crates/nikaia-compiler/src/lowered/check_core_method.rs crates/nikaia-compiler/src/lowered/view_changes.rs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_view_field_replaced_by_a_cut_of_itself_keeps_the_cut.nika tests/compiler/tests/a_view_field_replaced_by_a_cut_of_itself_keeps_the_cut.stdout
Commit: A cut of a view field views what the field views, not the struct
Body: The checker marks a text method's receiver that reads a view field (receiver_views, by the receiver's node, check_core_method.nika); the view-change walk (vc_view_of, vc_got_view) then roots the cut at what the field's root views (vc_field_view), so `self.rest = self.rest.after(m.end)` after `let line = self.rest.before(m.start)` is no longer NK2305; a local struct's cut still follows its source (`t.push_str` stays NK2305).
Fixes: #3529
Tests: new tests/compiler/tests/a_view_field_replaced_by_a_cut_of_itself_keeps_the_cut failed on the unfixed binary (NK2305 "`self` is changed here") and passes now; --both-settings --filter view 418 passed, --filter cut 61 passed; pre-push green, --only expectations green (929); clippy -p nikaia-compiler clean; lower-std fixpoint holds
Gate: green
Deviation: the issue's own probe (free fn `next(mut l: Lines)`, `let r = l.rest`) still gives NK2305: --tethers shows `Lines.rest` mixed there (own or view per value), and ADR-text-representation-v2 D21 says a mixed field handed back takes its struct, so that refusal is by design; the false refusal fixed is the view-field shape (method `next(mut self)` cutting `self.rest`)
Found: `struct Lines { rest: String }` + `fn next(mut l: Lines) { let r = l.rest; let m = r.find("\n") ?? return; l.rest = r.after(m.end) }` + `fn main() throws { let mut t = String(); t.push_str("a\nb\n"); let mut l = Lines { rest: t }; next(l) }` gives NK1343 (rustc: "cannot assign to `l.rest` because it is borrowed"; the method form `fn next(mut self)` the same): a mixed field replaced by a cut of itself should either be cut in place (ADR-text-representation-v2 D32) or be refused with an NK code, never an ICE; no decision yet which; suspected text_tiers.nika / the emitter's mixed-field assignment
Found: `struct Lines { rest: String }` + `fn first(mut l: Lines) -> String? { let m = l.rest.find("\n") ?? return null; return l.rest.before(m.start) }` + main `let mut l = Lines { rest: t }; let x = first(l) ?? return; l.rest = "zz"; print(x)` gives NK1343 (rustc: "cannot assign to `l.rest` because it is borrowed"); it should print the first line, as the method form `fn first(mut self)` does (lowered `-> Option<&'a str>`), since the contract says `from l` for both; the free fn is lowered `fn first(l: &mut Lines) -> Option<&str>`, tying the result to the borrow; suspected emit_function.nika's result-lifetime choice (borrows_from_something) for a `mut` struct parameter
Needs: none
Changelog: A cut of a view field is no longer refused when the field gets a new value: `self.rest = self.rest.after(m.end)` keeps `self.rest.before(m.start)` (#3529).
Issue: wrong I7: the issue's probe has a mixed field (nikaia check --tethers), where NK2305 is D21's; the false refusal is the view-field form, which the suspected cause (vc_view_of roots a field read at the param) explains
Friction: nikaia fmt rewrote 119 untouched lines of check_core_method.nika (`&& ... {` continuation bodies, the file on develop is not fmt-clean by the binary's fmt), so I kept only my hunk; scripts/probe.nika --file refuses an absolute scratch path
Reviewed: b4ec39aba27ea10c5431bc7952258bc96f267bc6054a1d4279eced567ce20c90
Pushed: local d8ae053b614b6b1e908d770912af515cd41187b4
Disk freed: none needed; target/nikaia-project-tests 447M, / 51G free of 252G, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
Supervisor: 2026-12-18: auto-accepted (Result/Deviation as written)
