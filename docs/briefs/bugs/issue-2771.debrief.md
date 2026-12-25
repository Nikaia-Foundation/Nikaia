1. **What cost the most:** two wasted build cycles. The first broke on a name clash: `walked_list` already existed in `text_tiers.nika`. The second used a two-way `link`, which turned the parameter static instead of making the list owned. Grepping the name first and probing the link's direction would have saved both.
2. **What I looked up:** how `text_tiers.nika` handles a named function passed as a value (it doesn't), and which helpers exist (`flow_args`, `link`, `demote_inside`, `place_of`, `holds_text`). The issue named only the file. Pointing at `method_kinds` would have saved about 8 turns.
3. **Checks:**
   - Useful: the probe matrix on `$NIKAIA_OLD` (named form, `make` form, closure, `for` loop, plain `Vec[String]`, `iter().map`), the fails-before run of the test, the fixpoint md5, the filtered tests in both settings, clippy on `nikaia-std` with `compiler`, and pre-push.
   - Wasted: the cycle that broke on the name clash.
4. **One change:** builder.md should say "before adding a helper to a large tools file, grep its name in that file". `lower-std` reports NK1148 only after a full cycle.
5. **What the issue lacked:**
   - `knowledge: Lowering | In text_tiers.nika, a named fn passed as an argument reaches method_kinds only as Expr::Variable, so element-to-parameter flows must be added there.`
   - `rules-gap: the Found did not say that the closure form fails separately (NK1102, not NK1343), so its "other forms" were not listed (I7 asks for them only on a traced cause).`
6. **Traps for the next builder:**
   - `Fact: Lowering | link() in text_tiers.nika joins both positions into one tier, so linking a literal list to a parameter can make the parameter static rather than the list owned; use demote_inside to force owned text one way.`
   - `Fact: Lowering | text_tiers.nika already defines walked_list (returns InnerList?); grep a new helper's name before the first cycle, or lower-std stops with NK1148.`
7. **Work area:**
   - `Fact: Text tiers | Element-to-parameter flows for named fns live in elements_by_name / list_walked_by, called from method_kinds in text_tiers.nika (2026-11-30, a20bcda2).`
   - `Fact: Text tiers | The closure form t.sort_by_key(fn(s) { first(s) }) is still NK1102 "parts are views" (2026-11-30, a20bcda2).`
