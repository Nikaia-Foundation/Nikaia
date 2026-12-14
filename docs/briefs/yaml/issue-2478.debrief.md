1. **Most cost:** working out the pipeline order: the hand-back pass `hb_text_field_roots` writes `ref`, then keeps, then the tiers. Then one wasted 12-minute cycle on a lowering defect in my own draft (a tuple-destructured `ref T?` gives E0308).
2. **Looked up:** ADR-views-v4 D5/D16/D32 text. I also found that D32's own example lowered with `keep n` and only "worked" by moving `n` (shown by `nikaia lower`). And I found where a struct parameter becomes `ref`: `hb_text_field_roots`, called from `walk_function` and `tier_hand_back`.
3. **Checks:** the probe matrix on the old and new binary (decisive), `nikaia lower` of a probe (decisive), three build cycles, the filtered program tests (run twice, because my first grep and head cut the summary: wasted), clippy and pre-push. The first tiers-only cycle was half wasted: probing with a hand-written `ref` first would have shown that the tiers change alone covers it.
4. **Change that would have saved most:** builder.md: "Before changing an inference, write the inferred form by hand (`ref`, `keep`) in a probe: if that passes, the defect is in the inference pass, not the later ones."
5. **Issue gaps:**
   - `wrong I7`: the traced cause covers only field paths. For a `for`-bound root, even a bare name fails, with NK1106 in check_core_places.nika.
   - `broke I5`: probe 3 uses `ref N`, which ADR-views-v4 D4 removes. The `n: N` form passed only by a silent `keep` inference, and the issue did not show the lowered output that exposes it.
   - `knowledge: Lowering and lower-std | hb_text_field_roots (text_tiers.nika) decides which plain private struct parameters are written ref before keeps runs, so "inferred keep" of a struct parameter is fixed there.`
6. **Traps for the next builder:**
   - `Fact: Probes | A probe that passes may pass by inferring keep: read the lowered signature (nikaia lower F.nika) before calling a view shape fixed.`
   - `Fact: Lowering and lower-std | An option bound by a tuple let over a match and passed to a ref T? parameter lowers to rustc E0308 (Option<&T> vs &Option<T>); match and call in the arm instead until fixed.`
7. **Work area (views and tiers):**
   - `Fact: Views and tiers | Field-of-a-lent-struct inference lives in text_tiers.nika: hb_text_field_roots/hb_stored_fields (writes ref), tier_struct_field (view kinds), and keeps.nika keeps_lent_into_views reads the result (2026-11-22, aba7482c).`
   - `Fact: Views and tiers | Loop-variable roots are refused by the checker before the tiers: check_takes.nika hands_over_path_of (NK2106) and check_core_places.nika check_core_places_a_declared_field (NK1106) (2026-11-22, aba7482c).`
