1. **Most turns:** the tail shape (`rest` as the body's last value). After the first fix in `tier_let`, it still gave NK1343. Finding the cause took a second cycle: `tier_block` closes the scope before `flow_result` runs, so `unkept_root` finds no local there.
2. **Looked up:** where text tiers decide view or owned, and which checks refuse with NK1104. That meant `flow_value`, `views_a_temporary` (#1287), `unkept_root`, `flow_result`, and the `check_*_leaves`/`check_expect` files. A pointer to `text_tiers.nika` `tier_let`/`flow_value` would have saved about 10 reads.
3. **Checks run:**
   - Probe matrix on the old and new binary: 10 shapes.
   - Two build cycles, the second also confirming the fixpoint.
   - The new test with `--both-settings`.
   - tests/compiler filtered by view, text, string, return, trim, keep and owned_after_view: all green.
   - `cargo fmt` and `pre-push`.

   Wasted: reading the `check_*` NK1104 sites. The fix was entirely in the tiers.
4. **One change:** a builder-facts line saying "NK1343 instead of NK1104 for text means the tiers mislabel a view; fix in `text_tiers.nika`, not the checker".
5. **What the issue lacked:**
   - `knowledge: Lowering | A String view that NK1343 refuses instead of NK1104 is decided in text_tiers.nika (tier_let / flow_value / tier_block), and the checker only compares the kinds it gets.`
   - Otherwise `complete`.
6. **Traps:**
   - `Fact: Lowering | In text_tiers.nika, tier_block closes the block's scope before the body's tail goes to flow_result, so anything asked of a tail local (unkept_root, lent) must be asked inside tier_block's last-statement branch.`
   - `Fact: Lowering | TierLocal.unkept marks a let whose text no keep holds; a let bound to a view of a call's result (views_a_temporary) now sets it too (#2182).`
7. **Same work area:**
   - `Fact: none`. My brief named no topic section and I measured nothing.
   - Still open, filed as a Found: `let t = s.replace(")", ""); return t.trim()` gives NK1343 on HEAD 5f86224a, 2026-11-22. The suspected cause is the keep plan in `buffers.nika` (not traced).
