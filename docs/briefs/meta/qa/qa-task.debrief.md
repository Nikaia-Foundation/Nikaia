1. **Time:** waiting on the cycle, mainly the `lower-std` and `unproved.nika --check` run (over 10 minutes). The diagnosis took only a few calls.
2. **Lookups:** how `unproved.nika --check` reports ("fell" exits 0), and which commit added the four indexes (`git blame` against the `--unproved-checks=error` lines).
3. **Checks:** `it function_values::`, four `tests/compiler` filters, unproved `--check`, fmt, clippy and pre-push. The second clippy run was needed only because my `head` cut off the first one's result line.
4. **Brief change:** have the input list each grown site as `file:line` with its blame commit, instead of only the per-file count.
5. `knowledge: Core | nikaia check crates/nikaia-compiler/src/assets.nika --unproved-checks=error lists every unproved site, old and new, so git blame on those lines picks out the batch's own.`
6. `Fact: Core | A commit adding a fixed index such as names[0] or params[0] to a compiler .nika raises the unproved ledger, so run nikaia run scripts/unproved.nika -- --check before committing and guard it with !list.is_empty() in the same condition.`
6. `Fact: Core | A change to the type a function value reads as must run it function_values::, which tests/compiler filters do not cover.`
7. `Fact: none`
