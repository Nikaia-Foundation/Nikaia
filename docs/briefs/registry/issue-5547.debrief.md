1. **Most time:** waiting on checks. `pre-push.nika` took about 10 minutes, twice, because its `warnings` step re-checks the whole tree. The touched-test filters took about 30 minutes. Most turns went into the probe matrix before the fix (about 50 small programs).
2. **Looked up:** which walk decides (tier pass and checker both end in `a_name_handed_on`), ADR-views-v5 D34/D5/D37, and the known-defect format (from commit 562bf9a5ac).
3. **Checks:** matrix before and after, `test --known`, seven `--filter` runs, clippy, `check_takes::` unit tests, `warnings.nika`, pre-push.
   - Wasted: the unit tests (the filter matches none), the second pre-push (timed out in `warnings`), and three separate `warnings.nika` runs that pre-push repeats.
   - My `tail -4` hid the name of a test that failed once in `taken`. It passed in two later runs, one with `--run-all`; the cause is unknown.
4. **One change:** have builder.md say to run `warnings.nika` only through pre-push, in the background, with full output to a file. The brief could also name checks already red on HEAD (here `prove_kept.nika:301`, NK1350).
5. **Issue lacked:**
   - `rules-gap`: it did not say which neighbouring programs must stay accepted (an alias stored in a list of views), and that decided the design.
   - `knowledge: Lowering | Whether a taking for lends or takes is decided for text and non-text alike by a_name_handed_on in check_takes.nika.`
6. **Traps:**
   - `Fact: Core | Write test output to a file and grep it: a tail of a few lines loses the name of a test that fails only once.`
   - `Fact: Core | pre-push.nika can be run on your files alone with a copied index in GIT_INDEX_FILE, so nothing is staged in the shared checkout.`
   - `Fact: Core | A test moved by nikaia test --known keeps its "// Known defect:" first line, as 179 tests in tests/ do (2026-12-26, 6b35d59038).`
7. **Same area next (taking `for`):**
   - `Fact: Views and taking for | Key file: check_takes.nika (a_name_handed_on, walked_returned_by_choice); callers in text_tiers.nika and check_core_stmt.nika; compare each shape with its .drain() twin.`
   - `Fact: Views and taking for | A name bound to the element counts only for a return; counting it for a store must keep "let a = word; seen.push(a.trim()); seen.push(a)" accepted (2026-12-26, d3e083d137).`
   - `Fact: Views and taking for | Touched tests at both settings: --filter _for_ 126, handed_back 83, returned 48, walked 40, taken 42, takes 181 passed (2026-12-26, d3e083d137).`
