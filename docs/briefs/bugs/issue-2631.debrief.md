1. **Most turns:** finding the cause. The issue pointed at the checker's move tracking and `tier_let`. The false NK1103 at the `let` actually came from the late walk in `text_tiers.nika` (`late_lendable`/`late_arms`), which lent a literal's names even when the list goes to a std keeper. Tracing that path through `std_container_args`/`unlinked_inside` (#2916) took most of the search.
2. **Looked up:**
   - ADR-views-v4 D5: a literal lends only while the value stays in the function.
   - Where the let NK1103 is drawn: `check_core_stmt.nika` `expect_kept_asked`.
   - Where the view-list drops are recorded and written: `check_core_view_lists_end` / `emit_view_list_drops`.
   - That #2916 changed the symptom from NK1343 to NK1103.
3. **Checks run:**
   - Probe matrix on the old and the new binary.
   - One cycle (lower-std, build, lower-std), clean, fixpoint held.
   - The new test against the unfixed binary: it failed with NK1103.
   - `tests/compiler` filters list, literal, lend, views_ and view_, all ok.
   - `it` filters `text_tiers::` and `views_`: 85 ok.
   - pre-push: green.
   - Wasted: one sed edit for a probe variant that left out `main`, and the time spent lowering probe u1 by hand to classify its second defect.
4. **Brief change:** when an issue's probe now gives a different code than the issue says, run `scripts/where.nika` on the new code's message first. That would have taken me straight to the right pass.
5. **What the issue lacked:**
   - `wrong I7`: the issue said NK1343, with the cause "checker move tracking or tier_let". Since c0895015b (#2916) the symptom is NK1103 at the `let`, and the cause is the late walk in `text_tiers.nika`.
   - `knowledge: Lowering | a let-bound literal lends its names (D5) through text_tiers' late walk, not through the checker's move state`.
6. **Facts for the next builder:**
   - `Fact: Core | a lent let-list (view items) gets a ::core::mem::drop(name) after its last-use statement even when that statement moves it (check_core_view_lists_end), so code that moves such a list hits NK1343.`
   - `Fact: Lowering | for an args-list miscompile, compare the inline call with the let-bound form on HEAD's binary first; they take different paths (std_container_args vs text_tiers late walk).`
7. **Work area (views and text tiers):**
   - `Fact: Views and text tiers | the key file is crates/nikaia-std/src/compiler/text_tiers.nika: late_arms/late_stmt/late_expr hold the late-read walk, and TierLate.literal_parts/kept_parts mark literals handed to std keepers (2026-11-29, e1dc1318).`
   - `Fact: Views and text tiers | the touched-test filters list 222, literal 84, lend 32, views_ 69 and view_ 166 all pass, and it text_tiers:: views_ passes 85 (2026-11-29, e1dc1318).`
