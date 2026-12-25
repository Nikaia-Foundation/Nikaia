1. Most time: the first `lower-std` with the old binary (5.5 min) and the later cycles. Most turns: choosing between binding every operand and only those that may move, and three rounds of fixing my own probe syntax (`t()?`, `env::args`, `derives`).
2. Looked up: `walk.held` (`emit_expr.nika`), which makes a node read as a bound name; `a_word_by_its_kind`; how the comparison lowering branches (`emit_core_binary`, `emit_core_against_a_length`, `emit_format_compared`).
3. Ran: about 45 probe programs over three matrices, two builds, the `lower-std` fixpoint, clippy, 7 `tests/compiler` filters, logic-sound, `it` prove/type_rules/abort, pre-push. Wasted: the first `lower-std` (I edited a helper right after it), the first `--known` run (no `.stdout` yet), and the first probe rounds.
4. In `builder.md`: "write the `.stdout` before the first `--known` run, and after editing a package's `src`, run `nikaia build` there and commit its `nikaia.derived` and `nikaia.lock`".
5. What the issue lacked:
   - `wrong I7`: it says a call with an effect would run twice; NK1194 refuses effects in a claim, only the move is real.
   - `broke I7`: the cause was not run in its other forms (kept argument, struct or list literal, text `+`, `n.a == num(n)`), which all failed too.
   - `knowledge: Lowering and lower-std | walk.held maps a node's key to the text emit_expr writes for it, so an expression can be bound once and read by name.`
6. Traps:
   - Fact: Probes | `nikaia test --known` counts a known defect without a `.stdout` as passing and moves it into `tests/`, even on an unfixed binary.
   - Fact: Every run | `nikaia test --project packages/logic-sound` rewrote `packages/logic`'s `nikaia.contracts` and `nikaia.proofs` and logic-sound's `nikaia.lock`; check `git status packages` after it.
   - Fact: Every run | A changed package source turns pre-push's `derived` red until `nikaia build` in that package rewrites `nikaia.derived`.
7. Same area:
   - Fact: Claims at run time | A checked `assert` is written by `emit_call_assert` and `emit_call_claim_bound` (`emit_core_calls.nika`), from the `FactClaim` that `check_core_an_assert` (`check_core_leaves.nika`) fills.
   - Fact: Claims at run time | Touched tests are `nikaia test --both-settings --project tests/compiler --filter claim` (18 passed) and `--filter assert` (14 passed), 2026-12-24, cc44c627.
