1. **Most time:** waiting on two build cycles. The second one was needed because the new rule also changed `runtime/lowered/hash.rs`, which the cycle's `git status` line does not cover: it lists only `compiler/lowered`. Next was finding the existing `it` tests that pinned `vec![..]` for lists the fix now places.
2. **Looked up:** how the checker types a number literal with no type on it (`Expr::LitInt => Ty::Unknown`), and where a list's open-number elements are recorded (`flow.open_elements`, keyed by the binding's id). I also checked the ADR-285 D34 and ADR-327 D9 citations. One `git grep` would have found the Rust tests pinning `vec![`.
3. **Checks run:**
   - The issue's probe on the old binary.
   - A probe varying the element shape (float, annotated, cast). This found the cause in one go.
   - The new test, fails-before and after.
   - 21 related program tests.
   - The affected Rust `it` test groups.
   - The `hash` unit tests, the fixpoint `lower-std`, clippy and pre-push.

   None were wasted. The 14 placement/over-budget tests all passed, but they were the right ones to run.
4. **One change:** builder.md's cycle `git status` line should include `crates/nikaia-std/src/runtime/lowered` (and `runtime/lowered.rs`). A rule change can move `std`'s own lowered files too, and that needs one more build for the fixpoint.
5. **What the issue lacked:**
   - `knowledge: Probes | an open integer literal is Ty::Unknown in the checker, so a check that matches on Ty::Named misses lists of number literals, while f64 literals are Named.`
   - `rules-gap: the issue could have named the shape that does work (an annotated or f64 list); one varied probe settles a cause like this, and no rule asks for that contrast.`
6. **Facts for the next builder:**
   - `Fact: Lowering and lower-std | a checker rule change can rewrite crates/nikaia-std/src/runtime/lowered/*.rs too; include runtime/lowered in the cycle's git status and commit runtime/lowered.rs with it.`
   - `Fact: Probes | a change to which lists are placed in the block turns red the Rust it tests that pin "vec![" on local lets (list_literal, fixed_size_array, numbers_by_use); grep crates/nikaia/tests/it for 'vec!\[[0-9]' first.`
