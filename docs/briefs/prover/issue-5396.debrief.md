1. **Cost:** the most time went to finding that `--bounds` proved the probe while `--unproved-checks=error` still refused it. The two walked with different settings, which I saw only after two full cycles, and that cost a third. After that: the re-proving `lower-std` cycles (7 to 20 min each), a `check --bounds` on one compiler file that I stopped at 600 s, and pre-push at about 15 min.
2. **Looked up:** ADR-prover-loops-v1 D5, D10, D14 and D19; ADR-prover-refusals-v1 D5; where NK1313 is raised (`bounds_report.rs`, `unproved`); how an open number gets its type (`check_numbers3.nika`).
3. **Checks:** build, `lower-std` to the fixpoint, clippy, fmt, warnings, `unproved.nika`, `ledgers.nika`, ten test filters, `it` subsets and pre-push. Wasted: my own comparison of all 357 `.bounds` files (its first version was also wrong) and most of the filters, since pre-push ran 1250 expectation tests anyway. Building at 124b1f83de was never done; I answered that item from its source and a later binary.
4. **One change:** the brief should say "run the issue's exact *Done when* command and `--bounds` on the probe before the first edit; if they differ, compare the walks' settings first".
5. **Issue:**
   - `wrong I7`: "no longer proved" was unmarked, and I found no build that proved the probe.
   - `rules-gap`: the issue did not say that its command and `--bounds` walked differently.
   - `knowledge: Ledger and bounds proofs | An untyped `let mut low = 0` has no type until its uses decide it, so prover facts about it must be filled in `check_numbers3.nika` after that.`
6. **Traps:**
   - Fact: Ledger and bounds proofs | An expression that leaves a loop (`?? break`, `?? continue`) must call `bounding_turn_end` in `bounding_children`, or a loop guess goes unchecked there and an index check is wrongly dropped.
   - Fact: Ledger and bounds proofs | `check --bounds FILE` inside a package reports the package's other files too, so copy a test to a scratch directory or read only its first section.
7. **Same area:**
   - Fact: Ledger and bounds proofs | Loop guesses are in `bounding_loop_guesses` and the search in `bounding_loop_invariant` (`bounds_walk.nika`); `unproved` in `crates/nikaia/src/bounds_report.rs` takes the build's own proof since 2861f2727b.
   - Fact: Ledger and bounds proofs | `nikaia run scripts/unproved.nika -- --check` took 3 min and gives compiler index 867, overflow 917, division 3 (2026-12-26, 2861f2727b); most of the fall from 965 and 953 is the changed walk, not new proofs.
   - Fact: Ledger and bounds proofs | A first uncached `check` of the #5396 probe rose from 195 M to 547 M instructions (callgrind, 2026-12-26, f4f6a4584f to 2861f2727b), nearly all in the bounds walk; a plain counter loop did not change.
