1. **Most time:** the build cycle (`lower-std`, cargo build, `lower-std`), which ran in the background. Finding the cause took about 8 reads. The decisive step was seeing that the range route (`bounding_and_range`) used to prove the index and that the new one-sided lin rule shadowed it.
2. **Looked up:** the input path (the brief says `map/qa/…` but the file is `map/qa-input.txt`). I also looked up where the `&` rules live (`bounding_lin` vs `bounding_range`), the `Expr::Index` and `Expr::Cast` variants, and which binary predates HEAD. The brief could have named the blamed commit and the test's `.bounds` file.
3. **Checks run:** the failing test on the current binary, then on `target/bins/bee8ec2439cd` (the saved binary from before the batch), which showed the break comes from 57144cc. After the fix I ran the cycle, the fixpoint, the two related tests and the `bounds` filter (47 passed). **Not run:** `pre-push.nika`, `cargo fmt --all`, and the `expectations` step. None were wasted.
4. **One change:** `qa-input.txt` should state the blamed commit. `develop-blamed.txt` exists but I did not read it. Running the failing test against the saved pre-batch binary (`target/bins/<sha>/nikaia`) per unpushed commit would also have named the culprit at once.
5. **Issue:** `complete`. There was no issue, only the QA input, and it held the failing diff.
6. **Traps:**
   - Fact: Ledger and bounds proofs | `bounding_lin` returns null for an element read (`data[0] as i64`). A rule that returns early on a one-sided null therefore shadows `bounding_range`, which proved that index.
   - Fact: Core | The QA brief's path says `map/qa/qa-input.txt`, but the input is `docs/briefs/map/qa-input.txt`.
7. **Next builder:**
   - Fact: Ledger and bounds proofs | The `&` rules are in `bounds_walk.nika`: `bounding_lin` (`Expr::Binary` BitAnd, around line 5407) and `bounding_range` (BitAnd, around line 3584, with `bounding_and_range`).
   - Fact: Ledger and bounds proofs | `tests/compiler/tests/a_u32_built_from_bytes_keeps_its_range.bounds` expects 15 of 17 indexes proved, checked 2026-12-14 at the commit that fixes 57144cc.
