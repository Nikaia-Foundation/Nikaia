1. **Time:** waiting on builds of `packages/logic`, which take about 4 minutes each (14 from an empty book), plus two full ledger checks and one compiler cycle of about half an hour. About a dozen of those runs were needed because the refusal names only places, not why a walk's trace differs.
2. **Look-ups:** how the trace and book work (`proofs_ask_as`, `bp_walk_adopted`, ADR-prover-graph-v1 D5a and D6, ADR-270 D19 and D22), and that the real `--locked` error sits below the 40 lines `ledgers.nika` prints.
3. **Checks:** useful were the clean-cache plain build against `--locked`, and the from-scratch book. Largely wasted were the second full `ledgers --check`, the `proofs.1` cold retest (I should have run cold first) and the fix cycle, which I built from code reading without first showing that a stale `unknown` was behind any of the 7.
4. **One change:** `suite.log` should carry the `Error: --locked:` lines, not the head of the build output.
5. **The brief lacked:**
   - `broke` or `wrong`: not judged, since the QA input is not an issue.
   - `rules-gap`: the input did not show the failing command's actual error.
   - `knowledge: Ledger and bounds proofs | A warm NIKAIA_CACHE_DIR can make a --locked build pass on a book that fails from an empty one, so judge a book only with an empty cache and no target/.`
6. Traps:
   - `Fact: Core | A sleep-then-cat of the newest task output can show an earlier task's result, so read the output file of the task id you mean.`
   - `Fact: Ledger and bounds proofs | scripts/ledgers.nika --check cuts a failed build's output at 40 lines, so rerun that directory by hand with nikaia build --locked and grep for ^Error.`
7. For the next builder:
   - `Fact: Ledger and bounds proofs | Reproduce in a copy (git archive HEAD packages/logic, crates symlinked beside it): empty cache, no target/, nikaia build --locked; 7 questions refused on b3b8faa88 (2026-12-23).`
   - `Fact: Ledger and bounds proofs | The trace logic is in crates/nikaia-compiler/src/proofs_answers.nika (proofs_ask_as, proofs_ask_normal, proofs_trace_adopted) and bounds_proven.nika (bp_walk_adopted).`
   - `Fact: Ledger and bounds proofs | A plain logic build keeps the committed 82975-line book byte-identical; a from-scratch build writes 14026 lines in 14 min and --locked still refuses 5 questions (2026-12-23, b3b8faa88).`
   - `Fact: Ledger and bounds proofs | Running the cheap tier before the --locked early return for an older solver's unknown does not change the 7 refusals (2026-12-23, b3b8faa88).`
