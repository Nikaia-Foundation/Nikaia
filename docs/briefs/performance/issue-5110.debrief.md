1. **Cost:** two full build-and-check cycles, about 6 and 9 minutes, then about 19 minutes of waiting on the last. The second was my own doing: my first draft reworded messages whose two types already read differently (the `expectations` step caught it), and an `at += 1` added an unproved overflow.
2. **Looked up:** `spoken`, `spoken_in` and `places` wording in `ty.nika`; `element_kind` in `check_literals.nika`; the caller in `check_core_args.nika`; which existing tests pin NK1154's wording.
3. **Checks:** `lower-std` with its fixpoint, build, pre-push, fmt, clippy, `it` (70 tests), unproved, `tests/compiler` filters `mixes`, `tuple`, `in_a_list`, `views`. Wasted: `cargo test -p nikaia-compiler --lib ty::` ran 0 tests, and the first round of clippy, `it` and filters had to be repeated.
4. **One change:** in `builder.md`, for a change to a message's wording, run `pre-push.nika -- --only expectations` and `unproved.nika -- --check` right after the first build, before clippy and the test filters.
5. **Issue lacked:**
   - `broke I7`: the Found named only the whole-type shape; a nested list and a tuple failed by the same cause, and value-first already worked. My report says `Issue: complete`, which was too generous.
   - `knowledge: Core | spoken(ty, other) in ty.nika says a type in a message against the other side, so two types that differ only in what is a view are told apart.`
6. **Traps:**
   - `Fact: Core | A String declared by the user can be typed as a view of static text in the checker, so wording that always says "view" is false for it; use spoken for a side only where both types are written the same.`
   - `Fact: Core | A counter written at += 1 in a compiler .nika adds an unproved overflow site; zip with a list instead, and run unproved.nika before the long checks.`
   - `Fact: Core | nikaia-compiler has no unit tests under ty::, so cargo test -p nikaia-compiler --lib ty:: passes with 0 tests run.`
7. **Next builder** (type wording in messages):
   - `Fact: Messages and type wording | Key files are ty.nika (spoken, viewed_parts, places_said_as_views), check_expect.nika (expect_type) and check_buildtime.nika (a_list_whose_elements_disagree).`
   - `Fact: Messages and type wording | Measure with nikaia run scripts/pre-push.nika -- --only expectations on staged sources: 1296 tests green on 2026-12-27, tree of 286b41e7.`
   - `Fact: Messages and type wording | spoken describes views one level deep, so Vec[(ref S, S)] and Vec[(S, ref S)] still read alike (2026-12-27, 286b41e7).`
