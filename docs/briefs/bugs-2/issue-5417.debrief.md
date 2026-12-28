1. **Cost:** six build and `lower-std` cycles of 7 to 13 minutes each. Three were precision repairs after the first sound version: operands of `(a && b) && c`, joining the sides of an `if` value, and calls that only lend a name.
2. **Looked up:** the evaluation-order precedents (`prover_reshaped_reads`, `prover_paths_changed`), the join (`prover_join_arms`), and the rule for `WALK_VERSION` (ADR-prover-loops-v1 D19).
3. **Checks:** probe matrix, 1720 expectation tests, unproved ratchet, ledgers, clippy, fmt, pre-push. Wasted: one uncached `lower-std` (4.5 min) that only confirmed the cached result, and two wide runs (test run, pre-push) made before the precision was right.
4. **One change:** builder.md should say that a prover change compares `nikaia check` findings on `scripts/*.nika`, old binary against new, before the first wide run. That takes a minute and showed the lost NK1308 guards that I only saw in pre-push.
5. **Issue lacked:**
   - `broke I7`: the traced cause named only `prover_follow_mutables`; the same fault sat in branch heads with a changing call, in `prover_loops.nika`, and in `bounding_claim` of `bounds_walk.nika`, where it read out of bounds.
   - `knowledge: Ledger and bounds proofs | The prover (prover_walk.nika) and the bounds walk (bounds_walk.nika) read conditions separately, so a soundness fault in one is probed in the other with --bounds.`
6. **Traps:**
   - Fact: Probes | `nikaia check --bounds` takes a kept walk from `~/.cache/nikaia/walks` keyed by the major `WALK_VERSION`, so a probe file the old binary checked shows the old answer until the version is raised or the file is changed.
   - Fact: Core | A fix that makes the prover forget more is compared on `scripts/*.nika` with the old and the new binary, since a lost guard shows there as a new NK1308 warning.
7. **For the same area:**
   - Fact: Ledger and bounds proofs | What an expression changes is in `prover_changed_by`, `prover_order`, `prover_forget` and `prover_joined_or_forgotten` (`prover_walk.nika`), and for the bounds walk in `bounding_overtaken` and `bounding_said_past` (`bounds_walk.nika`).
   - Fact: Ledger and bounds proofs | Lost proofs in our own code show as fewer `proven::` in a lowered file than at HEAD, and `nikaia run scripts/unproved.nika -- --check` holds the count (compiler: index 965, overflow 953, division 3; 2026-12-26, a211a04c).
   - Fact: Ledger and bounds proofs | `NIKAIA_NO_CACHE=1 valgrind --tool=callgrind nikaia check packages/toml/src/main.nika` took 326.2 M instructions at 3437f48aab and 327.8 M with the #5417 fix before its last precision change (2026-12-26).
