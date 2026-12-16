1. **Most time:** tracing where the receiver's type gets lost. I went `receiver_bindings` → `arguments_of`/`struct_parameters` → the ledger reader (`spelled_signature`, `Piece::Owner`) → `declared_function`. That was about 12 turns. The `lower-std` and build cycle was the longest wait, about 10 minutes.
2. **Looked up:** where a method contract's `self` type comes from (`declared.nika` `declared_function`, called from `ledger_items.nika` with `itself` already parameterised). Also that `struct_parameters` only covers the own package and the files beside it, and that `std.contracts` writes `self: ref Vec[T]`.
3. **Checks run:** the known test before and after the fix, `--both-settings` on it, five name filters (118 tests), the `lower-std` fixpoint, clippy on `nikaia-compiler`, pre-push. None was wasted. The `receiver` filter printed no result line. My extra rebuild after the cycle was a no-op (0.1 s).
4. **One change that saves the most:** builder.md should say that a format-only commit of a compiler `.nika` needs its own `lower-std` round. Then the "commit the format alone" advice would carry its cost, and the builder could decide up front.
5. **What the issue lacked:**
   - `knowledge: Lowering and lower-std | A method contract's receiver type is built in declared.nika declared_function, and the ledger only writes what it holds there.`
   - `knowledge: Core | A dependency's generic types never reach the checker's struct_parameters, so cross-package binding relies on the ledger signature alone.`
   - Otherwise the probe and the suspected cause were right: `complete`.
6. Traps the next builder will meet:
   - `Fact: Lowering and lower-std | nikaia fmt on a compiler .nika can reformat stale hunks elsewhere, and splitting them into a format-only commit costs a full lower-std round, because generated names follow byte offsets.`
   - `Fact: Core | A test that needs a package's library (use compiler_tests) cannot be probed with scripts/probe.nika; write it into tests/compiler/tests and run nikaia test --filter.`
7. Work area facts (Ledger and bounds proofs):
   - `Fact: Ledger and bounds proofs | Since 159e8c93 (2026-12-16), a method of a generic impl target is written in the ledger with a typed receiver, mut self: ref Shelf[T], not ref mut self.`
   - `Fact: Ledger and bounds proofs | Ledger signatures are read in ledger.nika spelled_signature (Piece::Owner and Piece::Typed) and written in receiver() of the same file.`
