1. **Time and turns:** little was spent; the longest waits were the clean `--locked` builds and pre-push. Most of the reading went into finding which side of merge `d4675e62f6` the lock came from.
2. **Lookups:** how `ledgers --check` builds (a clean copy with `--locked`), and that it has no option for one directory. The brief could have given both.
3. **Checks:** clean `--locked` build with the fix (needed), the same build without it (cheap proof), pre-push (needed). `cargo build` was a no-op, so it was wasted but cost almost nothing.
4. **One change:** have the input name the stale directory and `git diff <lane parent> <merge> -- <file>` for it, instead of a log tail that is mostly unrelated NK1308 warnings.
5. **What the input lacked:**
   - `rules-gap`: the `check.log` tail did not show the `tests/compiler: ledger stale` line; I had to grep for it.
   - `knowledge: Shared checkout | A driver merge can resolve a nikaia.lock conflict by taking develop's side, silently dropping the lane's pin move while Cargo.toml keeps it.`
6. **Traps:**
   - `Fact: Core | After a merge red on ledgers --check with "--locked" refused, compare the winnow-grammar rev in every nikaia.lock with Cargo.toml (seen at d4675e62f6, 2026-12-25).`
7. **Work area (CI and caches):**
   - `Fact: CI and caches | To check one ledger directory, copy its nikaia.toml, nikaia.lock, three ledger files and src/ to a temp tree with crates symlinked, run nikaia build --locked there and diff the four files (2026-12-25, 8db07c2e).`
   - `Fact: CI and caches | ledgers.nika -- --check took 593 s in the lane's check for the mark (2026-12-25, 7b74a402).`
