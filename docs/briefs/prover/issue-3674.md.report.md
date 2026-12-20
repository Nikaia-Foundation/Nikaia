Result: partial
Files: crates/nikaia-compiler/src/prover_walk.nika crates/nikaia-compiler/src/lowered/prover_walk.rs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_let_mut_of_a_checked_literal_is_read_through_its_fields.nika tests/compiler/tests/a_let_mut_of_a_checked_literal_is_read_through_its_fields.stdout tests/compiler/tests/a_let_mut_of_a_checked_literal_is_read_through_its_fields.asserts
Commit: prover: follow a let mut of a checked struct literal through its fields
Body: type_rules writes a literal of a ruled type as a checked block ({ assert(..); T{..} } or { let t = T{..}; assert(..); t }); prover_follow_mutables and prover_mutable_literal matched only a bare StructLit, so the fields were never followed and the rule was no fact after a changing call. New prover_built_literal finds the literal inside such a block (only claims beside it). Format-only commit 81284daa before it.
Part: #3674
Pushed: none
Tests: new a_let_mut_of_a_checked_literal_is_read_through_its_fields (literal, computed literal, typed call; 32 claims proved) failed on $NIKAIA_OLD (NK1300 `t.mask` is not a whole number the prover reads), passes --both-settings; --filter a_let_mut_of 14 ok, --filter literal 130 ok; lower-std fixpoint clean
Gate: green
Deviation: the `with` shape is not built: a `with` copy is never checked against the rule in its own package, so making the rule a fact after it would be unsound
Found: a `with` copy of a ruled type is not checked against its rule in its own package (ADR-369 D2 says every construction establishes it): `struct T { mask: i64, items: i64, assert(items >= 0 && items <= mask + 1; message: "items") }` `fn give(m: i64) -> T { return T { mask: 3, items: 0 } }` `fn main() throws { let s = give(4); let t = s with { items: 9 }; println(t.items) }` — `nikaia check --asserts` lists the rule checked at 1 point (the literal) and accepts, prints 9; it should refuse or check at the `with`; traced: type_rules.nika tr_changed_outside marks the type for any `with` instead of checking it, and type_rules has no types for the base; no decision yet on where the check goes (type_rules or the checker)
Found: `let mut t = give(n)` with no written type gets no given rule after it: with T as above, `fn f(n: i64) -> i64 { let mut t = give(n); assert(t.items <= t.mask + 1); return t.mask }` draws NK1300 "nothing before it shows it", while `let mut t: T = give(n)` proves; suspected type_rules.nika tr_given_elements (tr_built/tr_ruled_type know no call's return type; check: the same with the type written passes)
Found: a ruled field handed to a std call marks the type changed outside: with T as above plus `fn touch(mut self, i: i64) { if self.items < self.mask + 1 { self.items = self.items + 1 } }`, `fn main() throws { let mut t = T { mask: 3, items: 0 }; t.touch(1); println(t.mask) }` draws NK1300 at the end of touch on the rule, while `let k = t.mask; println(k)` passes; traced: type_rules.nika tr_changed_outside / tr_readers_of returns [] for a function not of the file, so a read-only i64 argument counts as a change
Needs: supervisor decision
Changelog: A `let mut` of a struct literal of a type with a rule is read through its fields: the rule is a fact after the literal and after a changing method call (#3674).
Issue: met I1-I13; the `with` shape depends on `with` being checked as a construction (D2), which the issue did not name
Comment: #3674 literal and typed-call shapes proved (test a_let_mut_of_a_checked_literal_is_read_through_its_fields); the `with` shape waits for a decision on checking a `with` copy against its rule in its own package
Friction: nikaia fmt reformatted 205 lines of HEAD's prover_walk.nika (&& continuations), committed alone first
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfkyvaANYaLDjyWFkZ
Supervisor: 2026-12-18: accepted; the with shape waits for #4054 (relabelled ready: ADR-369 D2 makes it a defect), #3674 blocked on it; #4055 and #4056 filed
