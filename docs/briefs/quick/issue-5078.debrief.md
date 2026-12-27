1. **Cost:** waiting, not searching. Two compiler cycles (6 to 8 minutes each) plus one extra build, because I edited `view_changes.nika` while the first cycle ran. Then the seven `--both-settings` filters (over 18 minutes) and pre-push.
2. **Looked up:** how `let mut` views are written through (`view_derefs`), ADR-views-v5 D9 on giving up against changing, and that `vc_assign` in `view_changes.nika` decides NK2305.
3. **Checks:** old/new probes, `test --known`, seven filters, six `it` modules, clippy, `unproved --check`, pre-push. Mostly wasted: the broad filters `view` and `change` (635 tests), which overlap in part with pre-push's 1202 `expectations` tests. The first 48-variant matrix had many invalid programs (NK1214, NK1103).
4. **One change:** `builder.md` should say to run the `mut` parameter twin and the "view still used" shape of a probe on the old binary before the first edit; both defects in `view_changes.nika` would then have been in the first build.
5. **Issue:**
   - `wrong I7`: the suspected flag gives `self` its type, but the fix was in `check_core_stmt_assign`; the flag is unchanged.
   - `rules-gap`: it says the `mut` parameter form works, but not that this form is NK1343 while a view of it is used.
   - `knowledge: Lowering and lower-std | a target that is a reference below is assigned through by adding its node to facts.view_derefs and unviewing the target type in check_core_stmt_assign.`
6. **Traps:**
   - `Fact: Lowering and lower-std | Do not edit a compiler .nika while a cycle runs: its second lower-std picks up the edit, and another build is needed.`
   - `Fact: Probes | nikaia test and the it tests can rewrite the toolchain line of tests/compiler/nikaia.lock and examples/http/nikaia.lock; check the diff and leave it out of the commit.`
7. **Same area:**
   - `Fact: Views and NK2305 | view_changes.nika decides NK2305: vc_assign judges assignments, vc_view_of says what a let views, vc_block_from says whether a view is used later.`
   - `Fact: Views and NK2305 | A view bound by a method call with ?? return is lent_only, so its later uses are not followed and a change under it is NK1343 (2026-12-25, 54c014cf64 plus the #5078 change).`
   - `Fact: Views and NK2305 | nikaia test --both-settings in tests/compiler: filter view 498 passed, change 137, mut_ 203 (run of 2026-12-25, tree of 675f32e5).`
