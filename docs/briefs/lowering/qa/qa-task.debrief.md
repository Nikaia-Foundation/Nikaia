**(1) Cost:** the repeated `check --unproved-checks=error` runs on the compiler package (over 2 minutes each, four of them) and several rebuild cycles to clear three sites. The last site was a prover limit that took small probes to isolate.

**(2) Lookups:** how to see which sites are new, since `unproved.nika` names only the file and count. Also that a closure calling `.get(at)` drops an earlier length guard.

**(3) Checks:** used were unproved `--check`, `range_spelling::`, `tests/compiler` filters `a_lambda` and `text`, clippy, pre-push and fmt. Wasted: my first foreground check hit my 115 s timeout, and the `nikaia fmt` trial on `text_tiers.nika` showed only old drift. The `echo waiting` calls did nothing.

**(4) One change:** make `scripts/unproved.nika --check` print the file:line of each site in a file that grew.

**(5) Missing from the input:**
- `rules-gap`: the failing log named the file and counts, but not the new unproved sites.

**(6) Traps:**
Fact: Core | A new `for i in a..b` in any `.nika` fails `range_spelling::` unless it is written `..<` or the line ends `// the end included`.
Fact: Ledger and bounds proofs | A lambda that calls `list.get(at)` makes the walk forget a later `at < other.len()` guard in the same loop body; move the lambda into a helper function (2026-12-25, 980fb794).

**(7) Work area:**
Fact: Ledger and bounds proofs | Find the new sites with `nikaia check crates/nikaia-compiler/src/assets.nika --unproved-checks=error > log` in the background (over 2 minutes), then filter `log` for the grown file and compare with `git diff origin/develop -U0` (2026-12-25, 980fb794).
Fact: Ledger and bounds proofs | After 980fb794 the compiler package's unproved counts are index 973, overflow 978, division 3, pub-field 0 (2026-12-25).
