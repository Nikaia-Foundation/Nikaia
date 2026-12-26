1. **Time:** waiting on whole-package checks, not turns: listing the unproved sites (6 min), lower-std/build/lower-std (about 20 min), then `unproved --check` with tests and clippy (under 20 min).
2. **Lookups:** which of the 965 overflow sites were new (the log names only per-file counts, so I intersected the refusals with `git diff origin/develop`), and that the compiler's counters already use `saturating_add`.
3. **Checks:** unproved, `range_spelling`, the copy and fix filters, clippy, warnings and pre-push; the filters overlap (`handed` alone ran 250), and `copies` was probably redundant.
4. **Brief change:** have `unproved.nika --check` print the `file:line` of sites on lines changed since `origin/develop`, so QA needs no separate 6-minute listing.
5. **What it lacked:**
   - `rules-gap`: the input gave per-file counts but no site lines.
   - `knowledge: Core | a counter that draws an unproved overflow in the compiler's .nika is written with saturating_add or saturating_sub, as bounds_height.nika does.`
6. Traps:
   - `Fact: Core | a .nika for head written a..b fails the it test range_spelling unless the line ends in "// the end included"; write 0..<n.`
   - `Fact: Core | nikaia check of one compiler file with --unproved-checks=error lists the whole package and took 6 min (2026-12-26, 08133447b6), so save its output to a file and filter that.`
7. Topic facts:
   - `Fact: Ledger and bounds proofs | crates/nikaia-compiler/src/nikaia.unproved holds per-file counts; measure with nikaia run scripts/unproved.nika -- --check --package crates/nikaia-compiler/src (overflow 953, current at cc5b19f9, 2026-12-26).`
