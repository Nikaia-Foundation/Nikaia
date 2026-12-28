1. **Cost:** the most time went to waiting. Pre-push plus `--only expectations` ran over 10 minutes, and the `--both-settings` filters `clone`, `copies` and `lock` ran about as long. The most work went into making `shared_fields` transitive and reading keep plans in `sharing.nika`.
2. **Looked up:** where the count is chosen (`sharing_of`), that the buffer plans were made after it in `emit_contracts.nika`, ADR-312 on `.clone()`, and which neighbouring gaps were already filed (#5450, #5294).
3. **Checks:** `lower-std` fixpoint, build, clippy, warnings, pre-push, expectations, 7 test filters, `it` units, and the new tests on the unfixed compiler. Wasted: the `--lib` unit run (0 tests), `nikaia run` on test files, the separate expectations run (pre-push already includes it), and a `lock` rerun after `nikaia_test_takes_a_blocks_last_run` failed once. I did not find that failure's cause.
4. **One change:** builder.md should say pre-push runs in the background and already covers `expectations`, and should drop the separate run.
5. **Issue lacked:**
   - `knowledge: Lowering | The buffer plans must exist before host.shared picks the counts, so emit_contracts.nika makes them first and passes them as facts.keep_plans.`
   - `rules-gap`: it did not list the sibling gaps from the same run (#5448 to #5450), so I probed the list and element shapes again.
6. **Traps:**
   - `Fact: Core | pre-push.nika already runs expectations and, with it, can pass 10 minutes (2026-12-26), so run it once, in the background.`
   - `Fact: Core | To show that a test fails on an old compiler, run OLD/nikaia test --filter NAME in tests/compiler; nikaia run on a test file only prints a hint, which a grep for errors hides.`
   - `Fact: Core | cargo test -p nikaia-compiler --lib sharing:: runs 0 tests; use -p nikaia --test it -- sharing.`
7. **Same area:**
   - `Fact: Keeps and shared counts | Key files: sharing.nika (kept_roots, a_keep_reaches, shared_fields), buffers.nika (what gets a put), emit_contracts.nika (order); see the reasons with nikaia lower FILE --sharing.`
   - `Fact: Keeps and shared counts | A private Shared field used from another file still gets Rc in its declaring file and Arc in the using one (261c1ad1, 2026-12-26).`
   - `Fact: Keeps and shared counts | nikaia test --both-settings --filter keep runs 357 tests, shared 44, tether 8, all green (tree of 261c1ad1, 2026-12-26).`
