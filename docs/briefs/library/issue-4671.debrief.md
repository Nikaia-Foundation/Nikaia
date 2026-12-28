1. The most time went to the build cycle and one long verification run (fixpoint, 197 programs, `it` filters, clippy), then pre-push at up to 7 minutes. The most reading went to finding how a copy's types could reach the checker.
2. Looked up: that rules are copied in `grammar_types.nika` straight after parsing, that `NK1350` is raised in `a_clone_seen` (`check_takes.nika`), and that rules are checked in `check_function_grammar` (`check_function.nika`).
3. Ran: three probes on the old and new binary, lower-std and its fixpoint, the new tests on `$NIKAIA_OLD`, the `grammar_` and `clone` programs, `it` grammar and specification, fmt, clippy, pre-push. Little was wasted: the verify script's first build had nothing to do, and the `clone` filter was broader than needed.
4. One change: have the brief run `where.nika` on the issue's NK code and name the raising function and the pass before it.
5. The issue:
   - `rules-gap`: it named no file or function for the suspected cause; `a_clone_seen` and `grammar_types_rule` would have saved most of the reading.
   - `rules-gap`: item 1 asks for the type as the rule writes it, but the checker sees only the copies' concrete types; the issue did not say that the written type is gone by then. My fix compares type names instead, and so loses one hint (in `Found:`).
6. Traps:
   - Fact: Core | A `nikaia test` or `it` run can rewrite the toolchain line of `packages/parser-generator/nikaia.lock` when the local rustc differs from the committed one; leave it out of the commit.
   - Fact: Lowering | `lower-std` also drops lines from `crates/nikaia-compiler/src/nikaia.proofs` (18 in cc6f03d5, 2026-12-23), so list that file under `Files:`.
7. For the next builder:
   - Fact: Grammar rules that take types | `grammar_types.nika` copies each rule per type list right after parsing (`expand_grammar_types` in `parser/mod.rs`), so the checker and emitter see only copies.
   - Fact: Grammar rules that take types | `GrammarRule.copied_for` (cc6f03d5, 2026-12-23) holds the types a copy was made for, their parts and struct field types; the checker reads their names in `state.flow.copied_for`.
   - Fact: Grammar rules that take types | `nikaia test --project tests/compiler --filter grammar_ --filter clone` ran 197 programs, all passing (cc6f03d5, 2026-12-23).
