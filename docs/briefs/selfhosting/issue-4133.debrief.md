1. **Most time:** the oracle's Cargo setup. Because of the symlinked checkout, Cargo counted the model crate as a member of the oracle's workspace, and it failed on `workspace.lints`. That cost one wasted compare run before I added `exclude = ["crate"]`. The 10-minute wait on `compare.sh` was mostly idle; it finished in about 2.5 minutes.
2. **Looked up:** where to get the port (a git fetch of 831e1c2 through the proxy), whether a `packages/*` package must pass `nikaia fmt` (no; only the `fmt_holds` guard runs over it), how `ledgers.nika` rebuilds the packages (`build --locked` on a clean copy), and the name of the grammar syntax ADR file.
3. **Checks run:** package `nikaia test` (twice), `compare.sh` (twice, the first failed on setup), `fmt --check` on json/yaml (only to settle the formatting rule, so partly wasted), the `fmt_holds` test, pre-push, and a locked build on a clean copy. Nothing was badly wasted; I did no build and no `lower-std`, since no compiler file changed.
4. **Biggest saving:** a line in the brief saying "a moved package's ledgers are checked by `scripts/ledgers.nika` (`build --locked`), and `packages/*` is under the `fmt_holds` guard, not `fmt --check`".
5. **What the issue lacked:**
   - `broke I3`: item 3 names pins (#3925's `nikaia.toml`, #4032's `tools/grammar_move`) without saying whether they exist; neither does.
   - `rules-gap`: the issue does not say that the oracle and the scripts depend on the winnow-grammar crate's own tree, so once moved they need a checkout to run.
   - `knowledge: Core | the port's source is fetched with a shallow git fetch of keywan-ghadami/winnow-grammar at the named rev; ~/.cargo/git holds only the pinned rev.`
6. **Traps:**
   - Fact: Core | A path dependency under a Cargo package that declares `[workspace]` becomes a member of that workspace; a checkout linked inside it needs `exclude = [...]`, or its `workspace = true` keys fail.
   - Fact: Tests and the gate | `packages/*` is formatted by no rule (json and yaml fail `fmt --check`); only `fmt_holds_over_std_the_examples_and_the_packages` guards it.
7. **Work area:**
   - Fact: Parser generator | `packages/parser-generator`: `nikaia test` gives 7 passed, about 29 s cold; `./compare.sh WG` against winnow-grammar at 831e1c2 gives 291/291 expand same and 120/120 check same in 2m39s (2026-12-19, commit 4ace84b6).
