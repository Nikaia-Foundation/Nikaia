1. **Most turns:** tracing why `Hold { text: n.raw }` gets no NK2106. I went through `hands_over_path_of`, `takes_away` and `check_core_places_a_declared_field` before finding that the text-tier pass marks the field view/either and the checker obeys it. Second cost: `nikaia fmt` reformatted all of `text_tiers.nika`, so I had to redo the edit on HEAD's copy.
2. **Looked up:** that a struct `String` field's view-ness comes from `text_tiers.nika` (`tw_mark`, `a_keep_position`, `fixed_by_publishing`), not from the checker. Also that `nikaia check` takes a file, not a package directory.
3. **Checks run:**
   - Useful: the probe on `$NIKAIA_OLD` and on the new binary, the neighbour probes (owned variant, `Vec` field, `push`), one cycle, `test --filter thrown`, the fails-before run, the files that implement `Error` in the packages, the `lower-std` fixpoint, and pre-push with expectations.
   - Wasted: `nikaia check` run in package directories (it needs a FILE), and the first `--bless` on a test with no `.stderr` file yet.
4. **One change:** a facts line saying "a struct field's text tier (view/mixed/owned) is decided in `text_tiers.nika`; the checker reads `want.is_a_view()` from it". That would have saved about 15 turns.
5. **What the issue lacked:**
   - `wrong I5`: the Found said the owned-`Node.raw` variant gives NK2106; on a21c9e229 it gave NK1343.
   - `rules-gap`: the decision named NK2106 without checking which code the checker's existing view-into-owned path draws (NK1106).
   - `rules-gap`: the decision did not foresee that owning the field asks `keep` on constructor parameters (NK2302) in files that use `keep`.
   - `knowledge: Lowering and lower-std | a String field becomes a view or mixed field through text_tiers.nika's tier decision, so a refusal about storing a view there is pinned in text_tiers (a_keep_position), not in check_core_places.`
6. **Traps:**
   - `Fact: Core | nikaia check takes one .nika FILE; to check a package, run it on each src file (packages/X/src/main.nika).`
   - `Fact: Core | a new test that expects a refusal needs an empty NAME.stderr before nikaia test --bless writes it.`
   - `Fact: Lowering and lower-std | pinning a struct's text fields as owned (a_keep_position) makes D2 ask for keep (NK2302) on each String parameter stored into it, in files that write keep.`
7. **Work area:** `Fact: none`. The brief named no topic section, and none was measured.
