1. **Most time:** finding where the cause lived. I spent about 15 turns in `keeps.nika` and `check_arguments.nika` before running `nikaia lower` on the passing and failing variants and diffing the `nikaia.contracts` they write. That diff (`keep a` against `a: ref String … from a`) pointed straight at the text-tier pass. After that, `lent_parameters` (uses == hand-backs) and `field_kinds` took a few reads.
2. **Looked up:** that a function's inferred keeps can be read from the `nikaia.contracts` written beside a lowered probe. I also had to find out that the text tiers (`text_tiers.nika`), not `keeps.nika`, decide whether a returned `String` parameter is lent, and how `read_here` and `count_use` work.
3. **Checks run:** the probe matrix on the old binary (useful: all three accepted programs failed there), one lower-std/build/lower-std cycle, the new test on both settings and on `$NIKAIA_OLD`, `it accepted_compiles::`, pre-push with expectations, and `nikaia-compiler --lib text_tiers`. That last one was wasted: it runs 0 tests.
4. **One change:** in builder.md's search rules, say "for a keep or lend question, lower the passing and failing probe and diff `nikaia.contracts` first."
5. **What the issue lacked:**
   - `wrong I7: the suspected files were check_core_stmt.nika and the keep inference; the cause was text_tiers.nika field_kinds.`
   - `knowledge: Core | Whether a String parameter is lent or kept is decided by the text tiers (lent_parameters in text_tiers.nika), and the lowered nikaia.contracts shows the verdict.`
6. **Traps:**
   - Fact: Core | `nikaia lower F.nika` on a scratch probe writes `nikaia.contracts` beside it, and diffing it between a passing and a failing variant shows a wrong keep, lend or `from` inference at once.
   - Fact: Core | `crates/nikaia-compiler/src/text_tiers.nika` was not in `nikaia fmt` style at 949dcdf5c (fmt rewrote 249 lines), so re-apply your hunk on HEAD's text rather than committing fmt's output.
7. **Work area:**
   - Fact: Views and text tiers | In text_tiers.nika, a String parameter is lent only when `flows.uses == lent_uses + arg_uses` (lent_parameters), and every walk of a bare name without `read_here` set counts a use (tier_expr → count_use).
   - Fact: Views and text tiers | Test for this area: tests/compiler/tests/text_view_read_before_rename (2026-12-19, ca093284).
