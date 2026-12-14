1. **Most cost:** finding which pass actually decides that a parameter is kept. I edited `keeps.nika` first, which took one wasted 15-minute cycle. Then I read 10k lines of `text_tiers.nika` before reaching `tier_struct_field`'s `back` flag. Build cycles in general cost about 10 to 15 minutes each, four in total.
2. **Looked up:** ADR-views-v4 D5, D8, D9 and D14. ADR-283 D27, and the fact that `places_stored` and `vc_kept_in_places` already exist for lent text. That the text tiers run before the keeps walk and rewrite `ty.is_view`, so keeps follows the tiers. The `hb_*` pass, which handles non-text results only. That #490's rebind lives in `check_core_stmt.nika`.
3. **Checks:** the probe matrix (p2 to p14, u1 to u13) on the old and new binaries; fails-before runs; the `view`, `keep`, `list` and `tier` filters; the #490 tests; `pre-push`; the fixpoint. Wasted: the `keeps.nika` cycle, which I reverted. The first commit attempt was refused because lowered files need `lowered.rs`.
4. **Brief change:** a *Locations* line saying "D8's lending of a `String` parameter is `text_tiers.nika` `tier_struct_field(back)` and `lent_parameters`, and the non-text one is `hb_fn`; keeps follows the tiers". That would have saved about 25 turns.
5. **Issue gaps:**
   - `wrong I7`: the issue names NK1102 as the cause, but under it lies NK2106 for `n.raw`, a D5 part store, refused even in the D8 return shape.
   - `broke I5`: the expected output depends on a struct source and that D5 case, which *To build* doesn't name.
   - `rules-gap`: no rule asks an issue to run its probe's D8 twin (the return form) to show the base it builds on works.
   - `knowledge: Lowering | lent text sources stored into a mut place already work via ADR-283 D27 (places_stored), only with the parameter written ref`.
6. **Traps:**
   - Fact: Lowering | Whether a plain `String` parameter is lent is decided by the text tiers (`text_tiers.nika` `lent_parameters`); `keeps.nika` only follows `ty.is_view`, so a keep-inference fix belongs in the tiers.
   - Fact: Shared checkout | `commit.nika` refuses lowered files without `lowered.rs` (whose digest names the set), so two re-lowering steps can't keep their lowered output in separate commits.
   - Fact: Probes | A caller that passes a literal (`walk("abc", out)`) makes the parameter `'static` and hides lending; pass `make()` or a loop view.
   - Fact: Lowering | A `let mut k = 0` open number counted as a text binding in #490's rebind until #2425's fix; a `Ty::Var` falls to `else => true` in `check_core_ty_names`.
