1. **Cost:** waiting, not turns. The first build cycle took about 20 minutes beside the driver's own builds, the `it` test build was killed for lack of memory and rerun (about 20 minutes in all), and `pre-push.nika` took over 10. In turns, tracing the cause through checker, emitter and ledger cost the most.
2. **Looked up:** where a `@stream` entry's type is declared (`declared_grammar` in `ledger_items.nika`), what `failing_items` and `step_throws` mean, and the model fix for `io::bytes` (#3460, `67ab5cf958`).
3. **Checks:** probe matrix before and after, `test --known`, 225 stream/grammar programs at both settings, yaml tests, 82 `it` tests, `--std --filter ledger`, clippy, fmt, warnings, pre-push. Wasted:
   - the first `it` run (killed)
   - one 10-minute wait on a `pgrep` that matched itself
   - several probes with my own slips (`Seq[..]` as a type, `io::stdin()`, `.first()` on a walk)
   - the yaml rebuild, after my old-binary comparison rewrote its contracts
4. **One change:** have `builder.md` order `CARGO_BUILD_JOBS=1` for the `it` build while the driver is building.
5. **Issue:** `complete`. It gave the probe, the expected output and the ADR, and left the cause to be traced.
   - `knowledge: Lowering | A walk whose Rust iterator yields Results must say failing_items: true in its Ty::Seq, or collect, map and sum are lowered for plain items and end in NK1343.`
6. **Traps:**
   - `Fact: Core | nikaia test or build with $NIKAIA_OLD rewrites the package's checked-in nikaia.contracts in the old form; run the new binary's build again before committing.`
   - `Fact: Core | A wait loop using pgrep -f TEXT matches its own command line and never ends; wait for a marker line in the output file.`
   - `Fact: Core | A test program in tests/compiler/tests cannot see a non-pub grammar of tests/compiler/src; test it through a pub function there.`
7. **Same area** (the brief named no topic section that I can confirm; I worked on ledgers):
   - `Fact: Ledger and bounds proofs | A change to declared_grammar's contract needs nikaia build in packages/yaml and benches/lowering, and nikaia test in tests/compiler, to refresh their nikaia.contracts (2026-12-25, ec3a1aee).`
   - `Fact: Ledger and bounds proofs | packages/yaml's bounds test is red without this change: it prints 109 operations, 84 proved where 107, 83 is expected, with at_column += 1 at line 2249 as the new checked row (2026-12-25, b53a4e1f3c).`
