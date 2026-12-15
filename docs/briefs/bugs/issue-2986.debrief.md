1. **Most time:** naming the commit that fixed the bug. No binary from before 2026-12-01 is kept in `target/bins` (only today's three), and a second `target/` is not allowed. So I could not bisect, and I named the fix from commit messages only.
2. **Looked up:** how a test finds the repository root (`env::current_main()` with four `parent()` calls, from `drive_ledgers_tree.nika`). I also found a sibling test, `a_rejected_guess_keeps_its_proved_answers`, that already pins a reduced form of this bug. The issue never names #2991, which is very likely the same defect.
3. **Checks:** the issue's probe with `$NIKAIA_OLD` (24 s), the new test once and then again with `--both-settings` (7 s and 11 s), pre-push, and the commit dry run. None was wasted. The first test run did not check that a book was written at all, so I added that check.
4. **One change:** when a comment says the probe already passes, the brief should give the date range to search (from the Found run to the commit that passed). It should also say that no fails-before run is possible when no old binary exists, so the builder doesn't hunt for one.
5. **What the issue lacked:**
   - `rules-gap`: the run that wrote the Found does not link #2991, filed the same day with the reduced shape and fixed by "a walk keeps every proved answer".
   - `knowledge: Core | target/bins keeps only the latest few driver binaries, so a fix older than about a day cannot get a fails-before run without a cold build`.
6. Facts for the next builder:
   - `Fact: Packages | A test that builds a repository package copies it with tar --exclude=./target into fs::scratch() and finds the repository with env::current_main() and four parent() calls; packages/yaml builds three times with --no-cache in about 10 s.`
   - `Fact: Core | A fix that landed before the oldest target/bins/<sha> has no binary for a fails-before run; say so under Tests: rather than building an old commit.`
7. Facts for the same work area:
   - `Fact: Ledger and bounds proofs | Book fixpoint probe: a copy of packages/yaml with ": > nikaia.proofs; rm -rf target; nikaia build; rm -rf target; nikaia build --locked" gives build=0, 1224 book lines, locked=0 (2026-12-05, d5fb6def4, 24 s).`
   - `Fact: Ledger and bounds proofs | tests/compiler/tests/packages_yaml_reaches_its_book_fixpoint_in_one_build pins the one-build fixpoint for packages/yaml (2026-12-05, commit 56f03a4d).`

The new test file changed on disk after my commit. I did not look at the change, so it should be checked against the committed version.
