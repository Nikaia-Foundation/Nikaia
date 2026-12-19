1. **Most cost.** Chasing q.nika, a loop that seemed to drop the given rule. The real cause was `println(t.len)` in another function: it put `Slot` into `tr_changed_outside`, which is by design. The other big cost was the cause of part 1: `prover_blocks_in` reads a block that is not "claims then value" blind, with no outside facts.
2. **Looked up.**
   - How `type_rules.nika` rewrites a literal (`tr_checked_literal`, the `{ let slot = ...; assert; slot }` form).
   - ADR-369 D2/D3.
   - Where a list's length comes from (`length_given`, `prover_length_of`).
   - That `tr_changed_outside` drops facts when a field is passed to any call.
3. **Checks.**
   - Useful: the probe matrix on the old and new binaries, the new test with `--both-settings`, the filters `rule`, `literal` and `length`, pre-push, `cargo check`.
   - Wasted: several bisect probes on q.nika; checking `benches/brc/fast.nika`, which doesn't yet contain the issue's `merge` rule.
4. **One change.** Builder.md should say: "before taking a probe's failure as a defect, check its other functions too; a field passed to a call anywhere in the file disables the rule facts (`tr_changed_outside`)".
5. **What the issue lacked.**
   - `broke I7`: the issue named no suspected cause; the cause was the blind block read in `prover_blocks_in`/`prover_claims_then_value`.
   - `wrong I5`: part 2's probe pointed at `benches/brc/fast.nika merge`, which doesn't hold that rule yet; the snippet had to be rebuilt by hand.
   - `knowledge: Ledger and bounds proofs | a struct rule is no fact anywhere once the file passes a field of that type to a call (tr_changed_outside)`.
6. **Traps.**
   - Fact: Ledger and bounds proofs | A block used as a value is read blind (`scope.blind()`) unless it is only claims then a value (`prover_claims_then_value`), so outside facts vanish inside it.
   - Fact: Ledger and bounds proofs | `tr_changed_outside` marks a ruled type as changed when any of its fields' names is passed to a call, even `println(t.len)`, which removes the rule as a fact in the whole file.
   - Fact: Lowering | `match stmt.node { Stmt::Let { ty, .. } => f(ty ?? continue) }` followed by `out.push(stmt)` lowers `ty` by value and draws rustc E0382; pass `ty` as a `ref Type?` instead.
   - Fact: Core | A probe with an unrelated type error (NK2605) still reports NK1300s; fix the probe's other errors first, so one file's mix of functions doesn't mislead.
7. **Next builder in this area.**
   - Fact: Ledger and bounds proofs | Struct-rule facts for loop elements are built in `type_rules.nika` (`tr_given_elements`, `tr_given_in_stmt`), and the literal check in `prover_walk.nika` (`prover_claims_then_value`, `prover_literal_fields`); as of 8fd675b2 (2026-12-02) index elements and rule literals inside list literals are still unproved.
   - Fact: Ledger and bounds proofs | The test filters `rule` (42), `literal` (90) and `length` (28) all passed `--both-settings` on 2026-12-02 at commit 8fd675b2.
