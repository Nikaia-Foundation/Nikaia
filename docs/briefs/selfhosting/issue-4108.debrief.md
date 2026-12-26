1. **What cost the most:** finding every place that pattern-matches `Item::Impl` or reads impl parameters: the checker, traits, collect, foreign, types, the emitter, the ledger and comptime. A new AST field also meant a bootstrap cycle: the old binary's `lower-std` stopped before it rewrote the lowered AST, so the first build failed with E0559. Then a `nikaia fmt` pass re-indented code I hadn't touched, and I had to strip those hunks out by hand.
2. **What I looked up:** that the impl rule lives in the Rust grammar block (`parser/mod.rs`, `rule impl_item`), not in `parser_grammar.nika`. Also: how `impl_parameters`, `bounds_declared_by` and `read_off_bounds` fit together, and that Nikaia has no NK code for an unused type parameter.
3. **Checks run:**
   - Run: the probes on the old and new binaries, the `an_impl_`, impl, trait, bound and generic_trait tests, clippy, pre-push and its expectations step, the new tests on the unfixed binary.
   - Wasted: `nikaia fmt` on the compiler's `.nika` files (pre-push checks only `cargo fmt`), the parser unit-test run (it has none), and two pre-push runs whose output I had to filter again.
4. **One change:** builder.md should say "do not `nikaia fmt` files under `crates/nikaia-compiler/src`; HEAD is not nikaia-fmt clean, and pre-push checks only `cargo fmt`". The other saving: the issue's *Locations* should list the `Item::Impl` match sites.
5. **What the issue lacked:**
   - `wrong I7`: it suspects `parser_grammar.nika`, but the impl rule is in `crates/nikaia/src/parser/mod.rs`.
   - `rules-gap`: item 2 asks for "the code an unused fn type param gets", but no such code exists; the issue should have checked that before ordering it.
   - `knowledge: Lowering | a new field on an ast.nika variant needs every exhaustive Item pattern in comptime_tree.nika and node_numbers.nika updated before lower-std rewrites lowered/ast.rs.`
6. **Traps the next builder will meet:**
   - Fact: Core | `nikaia fmt` re-indents untouched multi-line `if` conditions in compiler `.nika` files; don't run it there, since pre-push checks only `cargo fmt`.
   - Fact: Core | `adr-refs` is red on develop for ADR-rust-traits-v1, whose decisions are written as `* **Dn —` bullets that check-adr-refs doesn't parse.
   - Fact: Lowering | The impl/fn grammar rules are Rust (`crates/nikaia/src/parser/mod.rs`, the `grammar!` block); `parser_grammar.nika` is a lexical mirror that nothing calls.
7. **For the next builder in this area (Ledger and bounds proofs):**
   - Fact: Ledger and bounds proofs | An impl with its own parameters is stored as `impl."[T] Store[T] for Shelf"`; `ledger::impl_key_brackets` splits it, and `ledger_items::impl_declared_parameters` / `impl_head_bounds` give the names and bounds (2026-12-19, 09207b56).
   - Fact: Ledger and bounds proofs | `check_calls.nika` `read_off_bounds` treats an unbound (`?`) argument as meeting the bound, so a free impl-bracket argument passes at a call through a bound (2026-12-19, 09207b56).
