1. **Most cost:** the touched `it` tests took 3153 s (52 minutes) for 277 tests. After that came the long first `lower-std` runs of the crate (3½ minutes each, even for a small change to `parsed.nika`). Tracing NK1106 for `ref String?` cost about 8 turns before I time-boxed it.
2. **Looked up:**
   - How a Nikaia `Locked` lowers and the block rules of `Crossing::update` (nikaia-std `lock.rs`).
   - That `lock::Once` derives `Default` only when `T: Default`.
   - That `HashMap` adds seed generics to the struct.
   - That the return form is `-> ref String`; `-> ref(self)` does not parse.
   - That `fs::Path` needs `use std::fs`.
3. **Checks:**
   - Ran: `cargo check` (fast, useful), `lower-std` and its fixpoint, clippy, the `contracts::` unit tests, the touched `it` tests, pre-push, and the `kept`/`hole` compiler tests.
   - Wasted: the `parser::` unit-test filter matched 0 tests. Re-running the HEAD binary on the pre-existing red tests also bought nothing, since the gate state could have said they were already red.
4. **Change:** the brief should list the compiler tests already red on `develop`, and give the `it` filter's cost, so a builder runs the filters for the files it changed instead of 12 modules.
5. **Issue lacked:**
   - `rules-gap`: item 4 named "the Ops traits" without saying that LedgerOps' infer family calls Rust checker types (`Checked`, `Noted`), which makes the slice cut a decision.
   - `knowledge: Lowering | a crate-package struct that uses collections::HashMap gets __S hash-seed generics, so a record the Rust names plainly uses BTreeMap`.
6. Facts for the next builder:
   - `Fact: Lowering | lock::Once's Rust Default needs T: Default, so a Rust literal of a lowered record writes nikaia_std::lock::Once::new()`.
   - `Fact: Syntax gaps | a method result that is a view of self is written -> ref String, and -> ref(self) String is a parse error`.
   - `Fact: Lowering | an owned String? does not fit a ref String? struct field (NK1106), while plain String does`.
   - `Fact: Core | the `it` tests for 12 modules take about 50 minutes (2026-12-20, f847ad1e), so filter to the changed files`.
7. `Fact: none`
