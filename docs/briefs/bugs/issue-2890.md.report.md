Result: done
Files: crates/nikaia-std/src/compiler/prover_state.nika crates/nikaia-std/src/compiler/prover_walk.nika crates/nikaia-std/src/compiler/type_rules.nika crates/nikaia-std/src/compiler/lowered/prover_state.rs crates/nikaia-std/src/compiler/lowered/prover_walk.rs crates/nikaia-std/src/compiler/lowered/type_rules.rs crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/nikaia.proofs tests/compiler/tests/a_struct_rule_over_a_bytes_field_holds_at_its_literal_and_in_a_loop.nika tests/compiler/tests/a_struct_rule_over_a_bytes_field_holds_at_its_literal_and_in_a_loop.stdout
Commit: A struct rule is proved at its literal and holds for each element a loop takes
Body: The prover read a rule's checked literal `{ let slot = Slot{..}; assert(..); slot }` blind (prover_claims_then_value now accepts a first let of a struct literal); a field written `Bytes([])`, `""` or `x.clone()` now has a length (prover_literal_fields via prover_length_of, length_given follows `.clone()`); type_rules gives the rule as a fact at the top of a `for` over a parameter, a field of one, or a typed local whose list holds the ruled type (ADR-369 D3, tr_given_elements).
Fixes: #2890
Tests: new test fails on $NIKAIA_OLD (NK1300 `slot` is not a whole number the prover reads at 16:12 and 21:12; loop asserts at 27:9 and 36:9 not proved), green on target/fast with --both-settings; --filter rule 42 ok, literal 90 ok, length 28 ok; pre-push green; cargo check -p nikaia-std --features compiler clean; benches/brc/fast.nika gives the same one slot_of precondition error on the old and the new binary.
Gate: green
Deviation: the loop fact is left out where the file hands a field of the type to a call (`println(t.len)` puts Slot in tr_changed_outside, which is the existing D3 rule), so `for t in all { assert(t.len <= t.name.len()); println(t.len) }` stays unproved by design.
Found: an element taken by index has no rule fact: `struct Slot { len: i64, name: Vec[i64], assert(len >= 0 && len <= name.len()), }` `fn first(all: Vec[Slot]) -> i64 { if all.is_empty() { return 0 } let u = all[0]; assert(u.len <= u.name.len()); return u.len }` gives NK1300 "`u` is not a whole number the prover reads" on HEAD; ADR-369 D3 says the rule holds where a value is read; suspected type_rules.nika tr_given_in_stmt (handles only `for`), settled by adding a `let x = list[i]` arm.
Found: a rule literal inside a list literal is not proved: `struct Slot { len: i64, name: Vec[i64], assert(len >= 0 && len <= name.len()), }` `fn main() throws { let v: Vec[i64] = [1, 2]; let all: Vec[Slot] = [Slot { len: 0, name: v }]; println(all.len()) }` gives NK1300 "`assert(0 >= 0 && 0 <= v.len(); message: "the rule of `Slot`")` is not proved: it stands somewhere the prover doesn't look yet" on HEAD and on the old binary; ADR-369 D2 checks it at construction, where it should be proved; suspected prover_walk.nika: no walk into the items of an Expr::ListLit used as a value (cause unknown).
Found: a lowering defect: inside `for stmt in stmts { match stmt.node { Stmt::Let { names, ty, .. } => { tr_typed_name(words, seen, words.resolve(names[0]), ty ?? continue) }, else => {} } out.push(stmt) }` in type_rules.nika, the lowered Rust takes `ty` out of `stmt.node` by value, and rustc refuses `out.push(stmt)` with E0382 (use of partially moved value); a borrowed match should bind `ty` by reference; suspected lowering of a match binding used through `??`; worked around by passing `ty: ref Type?` to a helper, which compiles.
Needs: none
Changelog: Struct rules: a rule over a `Bytes` or list field is proved at a literal that writes `Bytes([])`, a text or a `.clone()` of a slice, and holds for each element a `for` takes from a parameter's or field's list of the type (#2890).
Issue: fits I1-I13; its part 2 probe (`merge` in benches/brc/fast.nika) is not in the bench file yet, so the brief's own snippet served as the probe.
Owner: none
Comment: none
Friction: q-probe chase: a loop with `println(t.len)` looked like a prover defect for several turns, but it was tr_changed_outside marking the type changed because a field goes to a call.
Disk freed: none; target/nikaia-project-tests 1.4G, / 9.3G free of 252G, no new cache entry over 100 MB
Reviewed: ca30f0298a132ca26821dbb1d4a45c143cd40e698fc08f2c2230592da0d25d8a
Pushed: local 8fd675b2554498a2ccf5fe46fa0d9742ec168caa
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-12-02: auto-accepted (Result/Deviation as written)
