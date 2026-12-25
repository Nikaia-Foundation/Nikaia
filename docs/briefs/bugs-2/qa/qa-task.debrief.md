1. **Most time:** waiting on the `unproved` check (about 4 min alone), the lower-std/build cycle and pre-push. My own slip cost one extra round: a `.bounds` line replacement didn't match the indentation and failed silently.
2. **Looked up:** which unpushed commit added the unproved index and which typed `pick + pick`. `qa-input.txt` named neither.
3. **Checks:** the failing test (both settings), the two lambda tests, `unproved --check`, `lower-std` and build, fmt, clippy and pre-push. Wasted: a waiter job that hit its time limit, and a second clippy run because I had cut off the first one's output with `head`.
4. **One change:** have the driver put the `git log origin/develop..HEAD -- <failing test's sources and named file>` candidates next to each red step.
5. **Issue:** complete. The log named both failures, and the refusal help pointed to the command that lists the sites.
6. Traps:
   - `Fact: Probes | A .bounds expectation is indented differently from the failure diff that shows it, so edit it by matching stripped lines and rerun the test before starting long checks.`
   - `Fact: Scripts | In a Nikaia list, prefer let last = xs.last() ?? return null over xs[xs.len() - 1]: the prover does not infer non-emptiness from a value derived from the list, and the unproved ledger goes red.`
7. `Fact: Ledger and bounds proofs | nikaia run scripts/unproved.nika -- --check lists only the file over its ledger; nikaia check crates/nikaia-compiler/src/assets.nika --unproved-checks=error names the sites and took 4m08s (2026-12-25, 5fa3c4aa4b).`
