1. **Most cost:** the bootstrap cycles. Each `lower-std` plus build takes 10–20 min, and I ran about six. Two of them came from rule choices I had to narrow afterwards. First, `match`-pattern bindings of `mut` parameters gave NK2108. Then a second build was needed when a list consumed by a taking `for` still got an emitted `mem::drop`. The new rule's own lowered output did not compile, so the new binary could not rebuild itself; I had to re-lower with `$NIKAIA_OLD` first.
2. **Looked up:** that the decision is D34 in `adr-views-v5.md`, not D33. Where the `for` head lowers (`emit_stmt.nika`, `owned_loops`). That the checker has no source text, so a finding can only point at a later read through `CheckLabel`. That keep inference (`keeps.nika`) runs separately from the checker. The `puts_its_argument` and `check_function_kept_params` helpers.
3. **Checks run:**
   - Useful: the probe on the old binary; the filtered `tests/compiler` runs (710, then 989 programs), which caught 9 regressions; `it` `text_tiers::`/`specification::`; `pre-push`; the fails-before run on `$NIKAIA_OLD`.
   - Wasted: the first full re-lowering under the broad rule (146 lowered files), whose output was later thrown away.
4. **One change:** builder.md should say that a checker rule that changes lowering everywhere is first tried on 5–10 existing `tests/compiler` programs of that shape, using a scratch `nikaia run`, before the first `lower-std`.
5. **What the issue lacked:**
   - `wrong I7`: the cause names `emit_core_calls.nika`; the head lowers in `emit_stmt.nika` via `owned_loops`. The governing decision is D34, not D33.
   - `rules-gap`: no rule asks the issue to say that the text-tier pass runs before the checker and makes values built from text elements views of the list, which decides when taking is safe.
   - `knowledge: Checker and views | the element's lent/owned typing is fixed at the for head, before any later read is seen, so a last-use decision for a for needs a syntactic pre-pass (check_last_walks), not the end-of-body handover analysis`.
6. **Traps:**
   - `Fact: Core | a checker change whose own lowered output fails rustc cannot rebuild itself; run "$NIKAIA_OLD lower-std", build, then lower-std with the new binary`.
   - `Fact: Checker and views | a for that takes a list must also be exempt from check_core_view_lists_end's view_list_drops, or the emitter writes mem::drop of the moved list (E0382)`.
   - `Fact: Checker and views | for elements of text, or a body that only reads or lends them, must keep lending: the tier pass has already typed values built from them as views of the list`.
7. **Next builder in this area:**
   - `Fact: Checker and views | the D34 last-use mark lives in check_last_walks (check_takes.nika), check_core_stmt_a_whole_list_owned and check_core_stmt_a_name_handed_whole (check_core_stmt.nika), and keeps_a_taking_walk (keeps.nika)`.
   - `Fact: Checker and views | under the narrowed rule a lower-std re-lowers 13 lowered files (2026-12-13, commit 12fe8a1f4); the broad first version changed 146`.
