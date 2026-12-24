1. **Most cost:** establishing that the trait side was the real obstacle. That took reading `text_tiers.nika` in long ranges and running about 20 small probes over three rounds. There were no builds, and the run took 9 tool rounds.
2. **Looked up:** ADR-views-v5 D8, D14, D16 and D32, Part I 6.5 and 6.6, `emit_trait_method` and `emit_item_lent_view` in `emit_item.nika`, `hb_trait_from` and `hb_every_way_out_built` in `text_tiers.nika`, and the commit messages for #1327 and #4493.
3. **Checks:** only probes with `$NIKAIA_OLD` and one `nikaia lower`. I ran no build, `lower-std`, pre-push or test. Wasted: one `probe.nika --file /tmp/...` call (absolute path refused), and two probes with my own errors (`from (n, m)` syntax, `len()` on text). I never built the issue's settling check (`ret_from` into `fed`); I inferred its result from the lowered trait signature.
4. **One change:** for a defect in a trait's method, have `builder.md` ask for `nikaia lower` on a variant that compiles, to read the trait's Rust signature before opening the checker or the tiers.
5. **What the issue lacked** (I did not open `docs/issues.md`, so the rule numbers rest on how the brief and `builder.md` paraphrase them):
   - `wrong I7`: the suspected cause names only `text_tiers.nika`, but the trait is lowered as `&'r Event` in `emit_item.nika`.
   - `broke I6`: the expected `hi` cites D14 as support, though D14's "no third reading" points the other way.
   - `rules-gap`: no probe of the neighbouring form that already works (`return n.ev` under the same signature), which shows the conflict at once.
   - `knowledge: Lowering and lower-std | A trait method's `-> T from n` lowers to `&'r T` for any non-copied struct, while a free function whose every way out is a literal returns `T<'r>` by value (#4493).`
6. **Traps:**
   - Fact: Probes | `scripts/probe.nika -- --file` refuses an absolute path, so run a scratchpad probe with `$NIKAIA_OLD run F.nika` instead.
   - Fact: Lowering and lower-std | `hb_traits_fed` carries only the positions a trait's `mut` parameter `from` names, not those its result's `from` names.
7. **For the next builder** (my brief named no topic section; I suggest a new one):
   - Fact: Views in trait methods | Key files are `emit_item.nika` (`emit_trait_method`, `emit_item_lent_view`) and `text_tiers.nika` (`hb_trait_from`, `hb_fn`, `declare_function`, `walk_function`).
   - Fact: Views in trait methods | On 2026-12-24 at fe261520d3, under a trait's `-> Event from n`, `return n.ev` runs and `Event { value: n.raw }` is refused with NK2106 and NK1104; #3799 waits for that decision.
