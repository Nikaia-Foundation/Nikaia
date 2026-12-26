Result: blocked
Files: none
Commit: none
Pushed: none
Tests: the issue's probe (`use std::bigint` / `fn main() throws { let a = bigint::BigInt::of(5); let b = bigint::BigInt::of(7); let c = a.add_own(b); let d = c.add(bigint::BigInt::of(1)) }`) run with `scripts/probe.nika --check` on target/fast/nikaia at develop c45f9940f: `Checked target/probe/main.nika`, exit 0, so the gap is real now that #2823 has landed
Gate: green
Deviation: none
Found: gap of kind 2, no decision yet: nothing says how a std method in Nikaia source marks itself as the consuming twin of another method. ADR-text-representation-v2 D42 says only that a std method "declares a consuming lowering of itself". The issue fixes the ledger key (`twin_of = "add"`) but not the source form. The only declaration mark Nikaia has is an attribute (ADR-331). An attribute the compiler reads is the language's own and each has its own ADR (`@inline` ADR-370 D1, `@text` ADR-grammar-input-v1 D14, both in check_attributes.nika). ADR-331 §5 reserves nothing for std but `meta::Attribute`, and D6 leaves reading an attribute on a `fn` undecided. Today the twins differ from `add` only by name and `keep self` (bigint.nika:614 `pub fn add_own(keep self, other: ref BigInt) -> BigInt sync`), and the emitter picks them from a name list (emit_core_args.nika `emit_call_consuming_twin`). Proposal: a language-own `@twin_of("add")` before the twin, allowed only in std's source. ledger_items.nika would carry it as an FnContract field `twin_of` (ty.nika), written and read by ledger_text.nika/ledger.nika as `twin_of = "add"`; check_core_method.nika would refuse such a method with NK1171, its note naming `add`; `emit_call_consuming_twin` would read the field. All of this is Nikaia, no Rust.
Needs: supervisor decision
Changelog: none
Issue: rules-gap: To build item 1 orders "a mark on the twin in bigint.nika" and gives only the ledger key's form; the source form is a language decision (ADR-370 and ADR-grammar-input-v1 D14 show that a language-own attribute takes an ADR), and the issue names none, so it could not be built without that decision
Owner: none
Friction: none
Disk freed: none (target/nikaia-project-tests 2.1G, / 7.4G free; no cache entries made by this run)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Needs: #3268
Supervisor: accepted 2026-12-05; decided as ADR-text-representation-v2 D43 (2c26bdc21), #3268 closed, #2837 requeued as run3.
