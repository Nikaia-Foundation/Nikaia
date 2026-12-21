1. **What cost the most:** finding where the comptime checker takes the declared type. The fix was to view `want` in `check_core_comptime_binding`. After that came three rounds of fallout I didn't predict: the removed Rust NK1166 test in `build_time.rs`, the spec example `20-nikaia-advance.md #4` (EXPECTED/COMPILES), and the `String?` regression in `a_comptime_option_crosses`. Each one cost a test run and, for the last, a full lower-std/build cycle.
2. **What I had to look up:** that ADR-views-v5 D11/D15 replace ADR-311 D3's NK1166 "no length" refusal. I also had to find where `String?` comptimes are already turned into views (`check_core_comptime_arrives` / `_nullable`, #1087), and the type constants `TEXT`, `TEXT_VIEW` and `ARRAY` in `ty.nika`.
3. **Checks run:**
   - the probe on HEAD's binary
   - `nikaia test --known`
   - two build cycles
   - `--filter comptime --both-settings`
   - the `it` modules `build_time::`, `fixed_map::`, `slices::` and `specification::`
   - clippy, fmt and pre-push

   Wasted: the first cycle. Running `--filter comptime` before building would have caught the `T?` mapping.
4. **One change:** for any issue that removes or narrows a refusal, the brief should say: "grep the NK code in `crates/nikaia/tests/it/`, `tests/specification/EXPECTED.txt` and `tests/compiler/tests/` before the first build."
5. **What the issue lacked:**
   - `broke I7`: no cause was marked. The cause is that `check_core_comptime_binding` checked the declared type as written, not as its view.
   - `rules-gap`: the issue merged the struct-field `String` case (it needs a decision) with the `Array`/`Fixed` cases (plain defects), so it couldn't be closed whole.
   - `knowledge: Lowering | the checker cannot see the text tiers' per-field choice, so a comptime struct with a String field stays NK1167 until a decision`.
6. Facts for the next builder:
   - `Fact: Core | removing an NK refusal also breaks the Rust it test that asserts it and the spec's EXPECTED.txt/COMPILES.txt lines for its example; grep the code there first.`
   - `Fact: Self-hosting | a comptime String? already turns into a view in check_core_comptime_arrives (#1087); mapping T? to a view earlier in check_core_comptime_binding breaks a_comptime_option_crosses.`
7. Fact: none. The brief named no topic section, and I didn't measure anything.
