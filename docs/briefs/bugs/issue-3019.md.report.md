Result: done
Files: crates/nikaia-std/src/compiler/view_changes.nika crates/nikaia-std/src/compiler/check_walked.nika crates/nikaia-std/src/compiler/emit_contracts.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/view_changes.rs crates/nikaia-std/src/compiler/lowered/check_walked.rs crates/nikaia-std/src/compiler/lowered/emit_contracts.rs crates/nikaia-std/src/compiler/nikaia.proofs crates/nikaia/src/view_changes.rs crates/nikaia/src/check/host.rs crates/nikaia/src/contracts/keep.rs tests/compiler/tests/a_list_keeping_a_lent_field_views_its_source.nika tests/compiler/tests/a_list_keeping_a_lent_field_views_its_source.stderr tests/compiler/tests/a_list_keeping_a_lent_field_used_before_a_change.nika tests/compiler/tests/a_list_keeping_a_lent_field_used_before_a_change.stdout
Commit: A local keeping a place read lent into a text field views that place (NK2305, not an ICE)
Body: view_changes.nika: new vc_stored_views/vc_stored_in/vc_lent_parts make the holder of a literal part the checker lends into a text field (facts.lent_fields) a view of the place it was read from: `let e = E { v: ns[0].raw }`, `es = ...`, `es.push(E { v: n.raw })` (a kept argument), also nested in a loop/block of the statement, with a `for` binding mapped to an element of the walked list; VcAsk gets lent_fields, passed from emit_contracts and check_walked. Rust plumbing only (for #557 / #125): view_changes.rs, check/host.rs, contracts/keep.rs pass the new set through.
Fixes: #3019
Tests: new a_list_keeping_a_lent_field_views_its_source (3 shapes: loop push, direct push + ns.push, let) FAILED on the unfixed binary with NK1343 x3, now NK2305 x3; a_list_keeping_a_lent_field_used_before_a_change passes (no false refusal of a use before the change, or of a copied i64 field); tests/compiler --filter view 337, lent 159, field 229, struct 82 all pass; probes p1 p2 p3 c d f give NK2305; clippy, cargo fmt clean; lower-std fixpoint clean
Gate: green
Deviation: none
Found: a list of structs whose text field the lowering lends keeps its source borrowed until the list drops, so a change after the list's last use ICEs: `struct N { raw: String }` `struct E { v: String }` `fn make() -> String { let mut s = String(); s.push_str("abc def"); return s }` `fn main() throws { let mut ns = [N { raw: make() }]; let mut es: Vec[E] = []; es.push(E { v: ns[0].raw }); println(es[0].v); ns[0].raw = make() }` gives NK1343 "cannot borrow `ns` as mutable because it is also borrowed as immutable" (HEAD build of this run), should print `abc def` (ADR-views-v4 D9: the view is no longer used); traced: check_core_stmt.nika check_core_view_lists_end only handles `Vec[view]` (check_core_a_list_of_views) and its sources only from the `let` value, not a `Vec[E]` of a struct with a lent field filled by later pushes (task-block List has no #[may_dangle])
Found: a lent text field changed through its holder ICEs: `struct N { raw: String }` `struct E { v: String }` (make as above) `fn main() throws { let mut ns = [N { raw: make() }]; let mut e = E { v: ns[0].raw }; e.v.push_str("x"); ns[0].raw = make(); println(e.v) }` gives NK1343 "cannot move out of a shared reference" (HEAD build of this run), should run or be refused by a checker code, never an ICE (the compiler's own NK1343 help); suspected: check_facts.nika lent_fields lends the part although the field is changed later (check: lower the probe and look for `E { v: &...}`)
Needs: none
Changelog: A text field of a local list's element stored as a view into another local list, then the list changed while the store is still read, is refused with NK2305 instead of an internal compiler error (#3019).
Issue: I1-I13 held; the suspected cause (vc sees only let views, not pushes) was right
Owner: none
Comment: none
Friction: a `match m[k] { null => {}, found => { found ?? continue } }` on a map lookup is only warning NK1216 in a program, but in lower-std the lowered Rust failed (E0308 at view_changes.rs:834), costing one build cycle
Disk freed: none (cache 2.7G, / 7.1G free of 252G, no new entry over 100 MB)
Reviewed: 60643cf1455ffb6897be112a82ddebe96fbc0bffe2471e1e46924d4bca287c94
Pushed: local 34d7c840f11d461f45c42e570fd211bca5ba0b92
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
