1. **Most time:** pre-push's `expectations` step, over 10 minutes for 1198 tests because a `.stderr` was staged. After that, repairing `text_tiers.nika` after `nikaia fmt` rewrote lines that weren't mine, and two runs I started and killed (a lower-std cycle and `nikaia test --filter view`, which was too broad).
2. **Looked up:** that the text tiers pass, not the checker, decides whether a result is a view (`views_a_temporary`, `flow_value`, `tier_let`, `tier_assign`), and where the ADRs live (`docs/specification/adr/`; I first guessed `docs/adr`).
3. **Checks:** useful were the probe matrix on the old and new binary, `--known`, ten test filters (307 passed), clippy, `cargo fmt --check`, the lower-std fixpoint and pre-push. Wasted were `nikaia test --std --filter tiers` (matched 0 tests) and the two killed runs. I never ran the new refusal test file itself on the unfixed compiler, only its shapes as single probes.
4. **One change:** have builder.md say to skip `nikaia fmt` on a source whose HEAD version isn't fmt-clean, and to start pre-push in the background with `timeout: 3600000` when a `.stderr` is staged.
5. **Issue:**
   - `broke I7`: it named no cause, not even a suspected one; I traced it to `views_a_temporary`.
   - `rules-gap`: it calls #5032, #5173 and #5279 "possibly the same" without their probes, so I couldn't compare them.
   - `knowledge: Lowering | A returned view that reaches rustc as NK1343 can come from text_tiers.nika making the result a view, which leaves the checker no owned String to refuse against.`
6. **Traps:**
   - Fact: Core | `nikaia fmt` on `crates/nikaia-compiler/src/text_tiers.nika` rewrites lines you did not touch, because the committed file is not fmt-clean (649 diff lines, 2026-12-26, 5e3cb11bd6).
   - Fact: Core | `nikaia test --known --bless-stderr` and similar blessing also records a refusal for a test meant to be accepted, so check that no `.stderr` appeared beside a `.stdout` test.
   - Fact: Core | Pre-push with a `.stderr` staged reran 1198 expectation tests and took over 10 minutes (2026-12-26, before 62e2cb62), so give it a long background timeout.
7. **Next builder in this area:**
   - Fact: Text tiers and views | `views_dropped_text`, `choice_sides` and `result_never_both` in `text_tiers.nika` decide whether a choice hands on a temporary's view (62e2cb62, 2026-12-26).
   - Fact: Text tiers and views | An element walked by `for` over a `ref` list is still refused with NK1104 when returned through a `let`; the suspected cause is `tier_let` lacking the `walked_part` exception (2026-12-26, 62e2cb62).
