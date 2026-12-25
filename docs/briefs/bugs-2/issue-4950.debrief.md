1. **Cost:** five build cycles (`lower-std`, build, `lower-std`). One was lost to `iter_mut`, one to NK1200's help text, and one to the unproved ratchet growing by 3. Reading the open-number code (`check_numbers4.nika`, `check_core_stmt.nika`) took the most turns before the first edit.
2. **Looked up:** which tables hold open numbers (`open_parts`, `open_elements`, `open_pair_walks`, `walk_lets`), where a tuple pattern is bound (`tuple_let`, `check_binds.nika`), and that a lambda's `fn((a, b))` is a `let` over a `__nikaia_tuple` name.
3. **Checks:** about 60 probes, 13 test filters, the Rust `it` filter, pre-push, clippy, the ratchet and fails-before. Wasted: one probe run after a failed build had left no binary, and the first round of filters, which I repeated after later edits.
4. **One change:** have `builder.md`'s cycle stop when the first `lower-std` refuses. As written, it goes on to build and probe for nothing.
5. **Issue:**
   - `wrong I7`: the suspected cause was only half of it; `tuple_let` also dropped the numbers of a tuple taken apart, so `zip` with `fn((a, b))` failed too.
   - `knowledge: Lowering and lower-std | A lambda's tuple pattern is a let over a __nikaia_tuple name, bound by tuple_let in check_binds.nika.`
6. **Traps:**
   - Fact: Core | `Vec` has no `iter_mut`; change elements with `for mut x in xs`, or `let mut x = xs.get(i) ?? continue`.
   - Fact: Lowering and lower-std | An open number's entry may be negative (`literals_placed` keys it `-node - 1`), so test "none" with `an_open_part`, never `>= 0`.
   - Fact: Lowering and lower-std | Typing a number that was open makes its additions count in the unproved ratchet, also in compiler files you did not edit.
   - Fact: Probes | `nikaia test --bless` on a new refusal test needs an empty `NAME.stderr` beside it first.
7. **Same area:**
   - Fact: Open numbers | Key files are `check_numbers4.nika` (walks, tuples, asks), `check_numbers3.nika` (deciding the type), `check_binds.nika` (`tuple_let`) and `check_flow.nika` (the tables).
   - Fact: Open numbers | Nested tuples stay untyped because a tuple's numbers are one flat `Vec[i64]`; both nested probes in #4950's report still give NK1343 (2026-12-25, ee016ca5).
   - Fact: Ledger and bounds proofs | `nikaia run scripts/unproved.nika -- --check` gives index 970, overflow 968, division 3 for `crates/nikaia-compiler/src` (2026-12-25, ee016ca5).
