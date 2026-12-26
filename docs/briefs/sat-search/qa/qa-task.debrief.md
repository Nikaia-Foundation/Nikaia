**(1) Cost:** the build and check cycles, roughly four waits of 5–9 minutes each. One was lost when `put ?? return` hit the `&match` defect.

**(2) Lookups:** where `walk-version` compares against, what `WALK_VERSION`'s `y` affects, and which of `get`, `first` and `last` lower correctly under `??`.

**(3) Checks:** `unproved --check`, the two field-of-elements tests, clippy, `pre-push` and push-mode `walk-version` were all useful. The first `check assets.nika --unproved-checks=error` listing was wasted, because `head -20` cut it before it showed the new site.

**(4) One change:** the driver should run push-mode `walk-version` with its short checks on the merged commit and list it in `qa-input.txt`. I found that second red only through `pre-push` on my own staged files.

**(5) Issue** (the QA task):
- `knowledge: Core | A probe file for scripts/probe.nika --file must be a relative path below the working directory, such as under target/, not /tmp or the scratchpad.`
- `knowledge: Ledger and bounds proofs | unproved.nika --check names only the file and count, and the site is quickest to find among the lines the unpushed commits added to that file.`

**(6) Traps:**
- `Fact: Core | A ?? that jumps over list.first() or .last(), passed straight as an argument, is NK1343, while .get(k) lowers correctly (2026-12-26, 1b248f50).`
- `Fact: Core | Two lanes can raise WALK_VERSION to the same number, so compare with origin/develop's value and not only with the parent commit's.`

**(7) Work area:**
- `Fact: Ledger and bounds proofs | unproved.nika --check reads compiler index 965, overflow 953, division 3 (2026-12-26, e7ee72a1), and ran in 397 s in the driver's check of 09d319fd.`
- `Fact: Ledger and bounds proofs | WALK_VERSION is in crates/nikaia-compiler/src/bounds_proven.nika, kept walks are keyed by x alone, and it is 59.2 since 1b248f50 (2026-12-26).`
