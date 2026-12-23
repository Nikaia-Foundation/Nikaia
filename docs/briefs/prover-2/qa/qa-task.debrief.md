1. **Most time:** repeated `lower-std` and build cycles. There were three: the guard drew NK2105 (`here` moved into `kept`), then `walk-version` went red only after everything else had passed.
2. **Looked up:** the new sites (a throwaway script matching `--unproved-checks=error` errors to the diff's added lines) and `WALK_VERSION`'s rule in `pre-push.nika`.
3. **Checks:** `unproved --check`, the `bounds` tests (70 passed), clippy and pre-push. The first pre-push and second `bounds` run repeated work only because of the version bump.
4. **Best single change:** have `unproved.nika --check` print the new sites (file, line, expression), not just per-file counts.
5. **Missing from the QA input:** the site lines, `rules-gap`; nothing else.
6. Fact: Prover | Any edit to a walk file, even an unreachable guard, needs `WALK_VERSION` raised in `bounds_proven.nika` or `pre-push` is red (`walk-version`), so raise it before the first cycle.
6. Fact: Core | To guard a value after `let mut kept = here`, test `kept.at`, not `here.at` (NK2105: `here` was moved).
7. Fact: Ledger and bounds proofs | `nikaia check crates/nikaia-compiler/src/assets.nika --unproved-checks=error` lists every unproved site of the compiler package in about 110 s (2026-12-23, on d2350fd4b3); after 3c4af191 the ledger is current at index 986, overflow 1005.
