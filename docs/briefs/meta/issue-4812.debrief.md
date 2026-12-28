1. **Most cost:** repairing my own first version. It wrapped a computed `T?` default in `Some` twice, falsely refused `Array` and `ref Vec` defaults, and put `0u32` suffixes into about 30 unrelated lowered files. Each repair took another build cycle. Extending the work to trait methods, `f32` fields and `Path` defaults also took many turns.
2. **Looked up:** ADR-option-default-v1 D7 (codes for a refused default), ADR-319 D2 (text as a `Path`), the NK1103/NK1116/NK1166 rows in `30-nikaia-tooling.md`, and which file does which part (`check_defaults`, `check_numbers5`, `emit_text`, `ledger_items`).
3. **Checks:** build cycles, probes, the seven new tests on the old and new binaries, nine `tests/compiler` filters, `it` (option_defaults, specification), clippy, pre-push. Wasted: the `nikaia-compiler --lib` run (0 tests), and one more cycle and re-bless because I ran `nikaia fmt` last.
4. **One change:** have `builder.md` say "run `nikaia fmt` on changed and new `.nika` files before the first bless". It asks for this only when starting from a draft.
5. **Issue lacked:**
   - `rules-gap`: it did not say whether trait methods' defaults and computed defaults are in scope; both had the same defect.
   - `rules-gap`: it did not say that `b: u8 = N` with an `i64` comptime, accepted until now, becomes a refusal.
   - `knowledge: Core | A literal default is checked in check_defaults.nika, its range in check_numbers5.nika, and its text at the call is written by held_literal/held_nullable in emit_text.nika.`
6. **Traps:**
   - `Fact: Core | nikaia test --bless does not create a missing .stderr: create an empty file first.`
   - `Fact: Core | Run nikaia fmt on a new test before blessing its .stderr, since tabs for spaces move the columns.`
   - `Fact: Lowering | Calling constant_fits on a new kind of place also types the literal, which adds suffixes to unrelated lowered files; a_field_number_fits only measures.`
7. **Same area next:**
   - `Fact: Defaults of options and fields | Key files: check_defaults.nika, check_numbers5.nika, emit_text.nika, emit_core_args.nika, ledger_defaults.nika, ledger_items.nika.`
   - `Fact: Defaults of options and fields | Check with nikaia test --both-settings --project tests/compiler --filter default: 26 passed (2026-12-24, dc827bf5).`
