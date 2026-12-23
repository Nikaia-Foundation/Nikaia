1. **Cost:** the `lower-std` cycles (first pass about 3–7 min, second 5–8 min) and two interruptions. The second killed the run during pre-push, which then had to run again. Formatting only my own hunks also cost several turns: I took correct `nikaia fmt` output for wrong and started a cycle too early.
2. **Looked up:** where a struct's `T::fields` walk is checked and emitted (`check_core_pilot`, `check_function`, `emit_misc`, `comptime_tree`), how `[T: Struct]` copies are keyed, and how a ledger key is added (`ty`, `ledger`, `ledger_items`, `ledger_ops`, `ledger_text`).
3. **Checks:** the issue and fix tests in both settings, nine filters, 41 `it` tests, clippy, fmt, pre-push and the fixpoint. Wasted: `--lib ledger:: types::` (matched 0 tests), the cycle after formatting (lowered text unchanged), and one pre-push that went red on a needless `.clone()` in my own test.
4. **One change:** tell the builder to run `scripts/warnings.nika` and `nikaia fmt` on new tests and changed files before the last cycle, not to leave them to pre-push.
5. **Issue lacked:**
   - `wrong I5` (nearest rule, number not rechecked): it names NK1135 for a number handed to `[S: Struct]`; the compiler gives NK1164.
   - `rules-gap`: it does not say whether two `Fn` parameters, or a method with one, must work; today only one shape-bound parameter of a free function is walked.
   - `rules-gap`: it is silent on `g::params` in a `Fn(g)` arm and on a `comptime` over a lambda's parameter.
   - `knowledge: Checker and views | Only one shape-bound type parameter of a free function is walked; a second one, or one in a method, draws NK1171 with a misleading help.`
6. **Traps:**
   - `Fact: Tests and the gate | cargo test --lib with ledger:: or types:: matches 0 tests; use cargo test --test it -- ledger_spelling:: ledger_determinism:: map_ledger:: function_types::.`
   - `Fact: Lowering | LOWERED_DIGEST covers the whole source set, so independent .nika fixes need one lower-std per commit; commit each before starting the next.`
   - `Fact: Core | An extra or missing tab in a wrapped condition may be nikaia fmt's own output; compare with a formatted scratch copy before undoing it.`
7. **Next in this area:**
   - `Fact: Function reflection | Key files: check_reflect_fn.nika (function keys, F::result), check_core_pilot.nika (walks, kinds), emit_misc.nika type_asked, comptime_tree.nika, and ledger_items.nika for parameter_attributes.`
   - `Fact: Function reflection | nikaia test --project tests/compiler --filter kind passed 45, field 310, comptime 52, lambda 102 (2026-12-23, sources of b28ebe175).`
