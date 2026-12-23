1. **Most turns:** finding out how a `std` type reaches a program. I needed to learn that a ledger entry adds the module to NK1186's list, and that generated code only sees a `lock::` path when the prelude re-exports the module. That took about 10 turns of grep. Telling a general view defect apart from one in `Once` took about 6 more probes.
2. **Looked up that the brief could have given me:**
   - the `std.contracts` key format (`returns = "from self"`, `ref(self) T`, `sync = "sync(f)"`, `crosses`);
   - that a constructor is a `::new` entry written `X()`;
   - that `crates/nikaia-std/src/lib.rs`'s prelude must `pub use` a module reached by path;
   - that `std.contracts` is `include_str!`'d, so the compiler must be rebuilt.
3. **Checks:**
   - Ran: the hand probes, three tests with `--both-settings`, `std_contracts_hand_`, the `it contracts::` tests, clippy, pre-push, and a fails-before run on `$NIKAIA_OLD`.
   - Nothing was wasted, apart from my first deref probe: it used a user method returning `ref i64` and drew an unrelated NK1257.
4. **One change that would save the most:** builder-facts *Lowered types and host traits* should say how to add a `std` type backed by Rust: contracts entries, a Rust item in `nikaia-std`, a prelude `pub use` for its module, a compiler rebuild, and the NK1186 `.stderr` files to re-bless.
5. **What the issue lacked:**
   - wrong I3: *To build* 1 writes `Once.new()`; `std` spells constructors `lock::Once()`.
   - wrong I7: *To build* 2 expected checker work, but the checker already treats a `from self` result as a view. The real D4 gaps are general defects that also hit user methods.
   - knowledge: Lowered types and host traits | a new `std` module reached by path needs `pub use crate::<module>` in the prelude of `crates/nikaia-std/src/lib.rs`, else rustc fails with NK1343 "cannot find module `<module>`".
6. **Traps for the next builder:**
   - Fact: Lowered types and host traits | Adding any `std` module changes NK1186's "`std` offers:" list, so `std_compiler_module_refused.stderr` and `std_private_module_refused.stderr` must be re-blessed in the same commit.
   - Fact: Probes | A view returned by a method, user or `std`, can be returned from a local or held while its receiver moves; the checker accepts both and rustc refuses them (NK1343), so test D4-style claims with `nikaia run`, not `check`.
   - Fact: Core | `std.contracts` is compiled into the compiler (`include_str!` in `crates/nikaia/src/contracts/mod.rs`), so a contracts edit needs `cargo build` before any probe sees it.
7. **Topic section:**
   - Fact: Lowered types and host traits | `lock::Once[T]` (`crates/nikaia-std/src/lock.rs`, `std.contracts` section `lock::Once`) is a `#[repr(transparent)]` wrapper over `OnceLock`, and its tests are `tests/compiler/tests/once_*.nika` (2026-12-20, commit 18e70c03).
