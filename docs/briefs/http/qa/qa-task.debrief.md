1. **Cost:** the background waits on the warnings count over the whole batch, `lower-std` and `pre-push` (each over ten minutes).
2. **Looked up:** that `packages/logic` is lowered into the compiler, `Vec::sort_by_key` having no `touches` line in `std.contracts`, and why `logic-sound` builds at `unproved-claims = "warn"` (its `nikaia.toml`, ADR-270 D30).
3. **Checks:** `logic-sound` tests, the touched compiler tests, `lowered_digest_names_its_set`, clippy and `pre-push` were useful. A `cargo test --test it -- lowered_digest` run matched 0 tests and was wasted.
4. **One change:** `qa-input.txt` should print every `census says` line ahead of the log tail, which cut off the `logic-sound` summary lines.
5. - `rules-gap`: the input did not say that `packages/logic-sound` was new in the batch and had never been through these checks.
   - `knowledge: Core | A test run of packages/logic writes test functions into its checked-in ledgers, so restore those files before committing.`
6. - `Fact: Core | scripts/warnings.nika with no PATH counts 0 files and prints green, so pass it the batch's .nika files.`
   - `Fact: Core | packages/logic is lowered into the compiler, so an edit under packages/logic/src needs the lower-std cycle before the commit.`
   - `Fact: Core | An assert on a call that reaches Vec::sort_by_key draws NK1194, because std.contracts gives a method that runs a lambda no touches line; bind the result with let first.`
   - `Fact: Core | lowered_digest_names_its_set is a tests/compiler program (nikaia test --filter), not a cargo test.`
7. `Fact: Ledger and bounds proofs | packages/logic-sound has 64 NK1300 above the warnings census (lg_sound.nika 21, main.nika 43), and its 18 tests pass (b6af1c3c, 2026-12-23).`
