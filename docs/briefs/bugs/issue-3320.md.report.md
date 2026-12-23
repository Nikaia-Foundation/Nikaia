Result: done
Files: crates/nikaia-std/src/compiler/check_takes.nika crates/nikaia-std/src/compiler/lowered/check_takes.rs crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/nikaia.proofs tests/compiler/tests/element_field_given_away.nika tests/compiler/tests/element_field_given_away.stderr
Commit: check: a field of a list's element given to a keeper is NK1131, as the whole element is, not a rustc move error
Body: Reproduced on develop 0bd512064: `let mut ns = [N { raw: make() }]; let mut e = E { v: ns[0].raw }; e.v.push_str("x")` lowered to `E { v: proven::read(&ns, 0).raw }`, a move out of a shared reference (NK1343); the same with `let ns`, without the later `ns[0].raw = make()`, and with `grow(e)` (a `mut` parameter). Part I 6.5 (taking a value out is written `remove`, `drain`, `.clone()`) and the `E { v: ns[0] }` twin, which already draws NK1131, say it is refused. Cause traced: check_takes.nika `an_element_given_away` matched only a bare `Expr::Index`; it now peels field reads down to the element when the value is stored in a field or passed to a keeper ("stored in"/"passed to"; a `let ... ?? return` over a field of an owned local's element, text_tiers.nika `lent_through_code`, stays accepted, the first broader draft refused it). Message: "it is part of an element of `ns`", help `ns[0].raw.clone()`, as `a_field_of_an_element_read_handed_back` words it. Unmutated `E { v: ns[0].raw }` still runs.
Fixes: #3320
Tests: new tests/compiler/tests/element_field_given_away (both settings green; on $NIKAIA_OLD it fails: "the program does not compile (rustc failed, not a refusal) NK1343"); nikaia test --filter element (119 ok), --filter ownership (60 ok), the 12 tests whose .stderr has "an element of" green; lower-std fixpoint clean with the new binary; pre-push green; clippy not run (only a lowered file changed in Rust)
Gate: green
Deviation: none
Found: a whole optional element of an owned list bound through `??` ICEs: `struct C { r: Vec[i64] }` `fn pick(fs: ref Vec[Vec[C?]], at: i64) -> i64 { let function = fs[0].clone(); let code = function[at] ?? return 0; return code.r.len() as i64 }` `fn main() throws { let fs = [[C { r: [1] }]]; println(pick(fs, 0)) }` gives NK1343 "Internal compiler error" (HEAD 0bd512064 plus this fix), should print 1 (its field twin `function.params[at].code ?? return 0` runs, lowered with `.clone()`) or be refused with a checker code; cause unknown, suspected the coalesce let lowering in check_core_stmt.nika (check: `nikaia lower` the probe and compare the `match` line with the field twin's)
Needs: none
Changelog: A field of a list's element moved into a field or a keeper that must own it (`E { v: ns[0].raw }` where `e.v` is changed) is refused with NK1131 and a `.clone()` help, as the whole element already was, instead of an internal compiler error.
Issue: wrong I7: the suspected cause (check_facts.nika lent_fields lending the part) was false; the lowering moved the field (`E { v: read(&ns, 0).raw }`, no `&`), and the checker's NK1131 element check missed a field of the element
Owner: none
Comment: none
Friction: none
Disk freed: none (cache 1.9G, 5.8G free, no new entry over 100 MB)
Reviewed: 3b78d019c81ea1bb6e463eeb0dd4d7275c82fc4a935e9b17361c57266b46f55f
Pushed: local ac36781d68d3851c978ea4be15918d5549623c87
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
