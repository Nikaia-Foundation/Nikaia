**(1) Cost:** about 2 h waiting on a `tests/compiler --both-settings` run (3,928 programs, load 12) that I then killed, and several `lower-std` cycles of 5-10 minutes each.

**(2) Lookups:** the culprit commit (found by running an older `target/bins` binary), the settle code in `bounds_derived.nika` and `bounds_proven.nika`, and whether a walk-version bump must be major.

**(3) Checks:** useful were the six failing programs, the 331-test old-against-new `--bounds`/`--asserts` diff (under 10 minutes), callgrind on `check.drive`, and pre-push with expectations and area-tests. Wasted were the two full-package runs, the `nikaia fmt` that I had to undo, and the first form of the fix (+3.0 %).

**(4) One change:** say in the QA brief and builder.md never to run the whole `tests/compiler` package, and to compare old and new binary reports per test instead.

**(5) The brief lacked:**
- `rules-gap`: it did not say which unpushed commit turned the tests red.
- `knowledge: Prover | Field rules are found during the walks, so an entry claim taken from a walk made before they are held must not be removed for good (daa9d626).`

**(6)**
- `Fact: Prover | A walk change that proves more after a faulty walk still needs a major WALK_VERSION raise, or the walks the faulty binary kept are reused.`
- `Fact: Core | tests/compiler holds about 3,900 programs and --both-settings does not finish in an hour under load; never run it whole.`
- `Fact: Prover | To see what a walk change moves, run check --bounds (--asserts) with old and new binary on each test with .bounds or .asserts, each copied alone into its own directory.`
- `Fact: Core | nikaia fmt on bounds_derived.nika rewrites about 140 unrelated lines, so keep a copy before formatting.`

**(7)**
- `Fact: Ledger and bounds proofs | 2026-12-22, daa9d626: cold callgrind check --bounds scripts/drive.nika (fast, NIKAIA_NO_CACHE=1, fresh XDG_CACHE_HOME, blocking io) 38,082,052,250 Ir, against 38,081,792,166 at 5a3fa4d19.`
- `Fact: Ledger and bounds proofs | 2026-12-22, uncommitted trial on 5a3fa4d19: assuming every derived claim at a body's entry cost 39,228,356,473 Ir (+3.0 %); letting only the first derived_settle add claims cost nothing.`
