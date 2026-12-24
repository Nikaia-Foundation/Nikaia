1. **What cost the most:** tracing the cause. The issue pointed at the emitter. The real fault was in the 10k-line `text_tiers.nika`. I read `flow_result`, `lendable_sides`, `hb_fn` and `decide_tiers`/`lent_parameters` before I found the `read_here` and `count_use` asymmetry. The two build cycles (about 15 minutes each, the first a cold build of a stale binary) cost the most wall time.
2. **What I looked up:** ADR-views-3 D12 (a returned parameter is a view). That `hb_*` leaves out text, so the tier walk decides it. How `lent_parameters` counts uses. The brief could have named `text_tiers.nika` and `lent_parameters` as the place where a parameter's tier is decided.
3. **Checks:**
   - Useful: the probe matrix on the old binary, about 15 shapes. Its pairs (`trim` against a cut, a single call against a nested one) located the cause without debug prints. Also useful: the filtered `views_`, `keep_` and `text` programs, the `it` tests `text_tiers::`/`views`, pre-push and the fixpoint rebuild (0.1 s).
   - Wasted: none, except running the issue's probe as written. It fails on NK1214 for an unrelated reason.
4. **One change that would save the most:** builder.md, or the facts, should say that a text parameter's view-or-owned type is decided by `lent_parameters` in `text_tiers.nika`, from its use counts, so print or compare those counts first.
5. **What the issue lacked:**
   - `broke I5`: the probe does not compile (NK1214 on `s[(i ?? 0)..]`), and its expected `lo` is wrong (the program prints `llo`).
   - `wrong I7`: the suspected emitter place was not the cause. The text-tier pass did not lend the parameter, and the `EitherText` was only its result.
   - `rules-gap`: nothing asks an issue to name the contrasting shape that works, here `s.trim()` in place of the cut. That pair would have pointed straight at the counting.
6. **Traps for the next builder:**
   - `Fact: Checker and views | A String parameter is lent (a view) only when lent_parameters (text_tiers.nika) finds uses == lent_uses + arg_uses, and every Variable that tier_expr walks without read_here counts as a use, so a new expression form over a parameter must set read_here or it un-lends the parameter.`
   - `Fact: Checker and views | An EitherText parameter in the lowered Rust of a private fn is the tier walk's verdict, not the emitter's: probe the same body with one caller passing a literal and one passing f(f(..)) to see where it flips.`
