1. **Most cost:** the test runs. The eight-filter `tests/compiler` run went through twice, because I dropped the code union only after the first run had started. `pre-push.nika` also took over 10 minutes and outlived its 600 s foreground limit.
2. **Looked up:** how a trait method's column is built (`keeps_infer`, edges in both directions), `keep_marks_past_trait`, where the NK1265 texts live (`contract_changes.nika`), and that trait methods have no default bodies.
3. **Checks:** old/new `lower-std` and build (two cycles), 11 probes, eight test filters, 33 `keeps::` unit tests, clippy (twice), `warnings.nika`, pre-push. Wasted: the first filter run, the first clippy run (I filtered its output and lost the exit code) and the overlapping filters (`keep` already covers several).
4. **One change:** have `builder.md` say to settle the final shape with probes before any test run, and to run `pre-push.nika` in the background.
5. **Issue lacked:**
   - `wrong I4a`: it orders NK2302 for a default body, but the parser refuses default bodies in traits.
   - `broke I11`: it did not name `contract_changes.nika`, or the callers in two tests that then need `keep s`.
   - `rules-gap`: it did not say that the union must stay for data (copies, values that stay in the body) when it goes for code.
6. **Traps:**
   - Fact: Core | The first `keep` written in a test file turns on NK2302 for the whole file, so its other functions that keep a parameter need the mark too.
   - Fact: Core | `nikaia test --known` on a known defect without an expectation file passes and moves it into `tests/`, so write its `.stderr` by hand first.
   - Fact: Core | `pre-push.nika` can take over 10 minutes with compiler files staged (2026-12-26, before 2a157000), so run it in the background.
7. **Same area:**
   - Fact: Keep and trait columns | Since 2a157000 (2026-12-26) a trait method's code column is only its signature's marks, while data still takes the impls' union through the edges in `keeps_infer` (`keeps.nika`).
   - Fact: Keep and trait columns | NK1264 for a package's own trait is in `keep_marks_past_trait` (`check_keep_marks.nika`); check with `nikaia test --project tests/compiler --filter a_trait_` (24 passed, 2026-12-26, tree of 2a157000).
