1. **Most cost:** finding why `nikaia fix`'s repair of `ident_at` drew NK1104 (probes over one file, two files and two packages), then three tries to get a test that failed on the old binary.
2. **Looked up:** `tier_beside_fields` and `payload_text` read the package's own files only; how NK1350's hand-back pass (`copied_hand_back`) relates to the text-tier walk.
3. **Checks:** the `hands_back`, `copy` and `clone` filters, `examples::`, clippy and pre-push were all used. Wasted: two runs of the new test that passed on the old binary, and one pre-push that was red on `derived` because I had restored the ledgers.
4. **One change:** `qa-task.md` should say to check first whether a red directory or file guard is caused by untracked leftovers in the lane checkout (`git ls-files DIR`).
5. **Issue (the QA input):**
   - `rules-gap`: it did not say that `examples/http` held no tracked file.
   - `knowledge: Probes | NK1350 for a handed-back copy is not raised when the call is matched directly (match f(x)), only in forms such as let n = f(x), so copy the warning probe's shape into the test.`
6. Traps:
   - `Fact: Probes | nikaia run did not show the NK1350 a test looked for; assert a warning through nikaia check.`
   - `Fact: Core | An edit to a tools/<pkg>/src/*.nika needs nikaia build in that package and its nikaia.derived and nikaia.contracts committed (pre-push derived), leaving an unrelated nikaia.lock pin change out.`
   - `Fact: Core | A moved examples/ directory leaves an ignored target/ behind that turns examples::no_example_is_neither_run_nor_declared red in that checkout only.`
7. Fact: none
