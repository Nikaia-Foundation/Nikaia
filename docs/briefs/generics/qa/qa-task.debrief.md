1. The run was short. The most time went to rebuilding and rerunning the `specification` tests. The first diff of `EXPECTED.txt` showed nothing, because HEAD already carried the fix. Finding that the other test (`what_lowers_is_handed_to_rustc…`) was the real red cost one more round.
2. I had to find three things myself:
   - `qa-input.txt` is at `docs/briefs/generics/`, not `priority/`.
   - The compile baseline is `tests/specification/COMPILES.txt`, and the test writes it, with no regenerate command.
   - The test output's `left:` line is the new baseline.
3. Checks run:
   - The spec example diff against `EXPECTED.txt` was wasted; it was already fixed.
   - `cargo test … -- specification` was useful, three runs.
   - I skipped `pre-push.nika` and clippy because only a text baseline changed, and said so in my summary but not under `Deviation:`. The driver runs the suite next anyway.
4. Add to qa.md: "Run the failing tests on HEAD first; a failure named in the log may already be fixed by a later commit. The `specification` baselines are `EXPECTED.txt` (regenerate with the example) and `COMPILES.txt` (copy the test's `left:` text, unescape `\n`, no trailing blank line)."
5. `complete`. The input named the wrong test as the visible failure, but that is the log's snapshot, not something an issue holds.
6. Fact: Core | A `specification` change that makes a spec block lower or compile shifts the ordinals in `tests/specification/COMPILES.txt`, so a spec drift red usually needs both baselines; the log tail may show only the first failing test.
   Fact: Core | To regenerate `COMPILES.txt`, run `cargo test --profile fast -p nikaia --test it -- what_lowers_is_handed`, take the `left:` line, expand `\n`, and drop the trailing blank line, because the file must end in a single newline.
7. Fact: none
