1. **Most cost.** Waiting about 10 minutes for the build cycle. The search itself was short: from the NK1300 message to `hold_unreached`, then `tr_checked_literal`, then `prover_blocks_in`, about 12 turns. Also one round lost because `nikaia test --bless` does not create a missing `.stderr`.
2. **Looked up.**
   - The NK1300 message comes from `prover_passes.nika` `hold_unreached`.
   - Rule literals are rewritten in `type_rules.nika` `tr_checked_literal`.
   - The two walks in `prover_walk.nika`: `prover_calls_in` covers literal parts, `prover_blocks_in` did not.
   - The brief could have named `prover_blocks_in` instead of a vague "walk into ListLit".
3. **Checks.**
   - Run: the probe matrix of 10 shapes on the old binary, then on the new one; the build cycle plus a second `lower-std` (fixpoint); two new tests under `--both-settings`; the test filters rule, proved, claim and literal; clippy on nikaia-std; pre-push.
   - Wasted: the `probe.nika --file` attempt (refused the scratchpad path) and the `--bless` run.
4. **One change.** In builder.md: a new `.stderr` test is recorded with `nikaia check tests/NAME.nika 2> tests/NAME.stderr`, run from `tests/compiler`, because `--bless` only rewrites an existing one.
5. **What the issue lacked.**
   - `wrong I7`: the suspected "no walk into the items of an Expr::ListLit" is half true. `prover_calls_in` does walk the items. The missing walk was in `prover_blocks_in`, which lacked all literal forms (tuple, struct fields, `with` too).
   - `broke I7`: the issue named only the list shape. Tuple, nested struct literal and `with` failed the same way and were not named.
6. **Traps.**
   - Fact: Probes | `scripts/probe.nika --file` takes only a path below the working directory, so for a scratchpad probe run `target/fast/nikaia run F.nika` from the scratchpad.
   - Fact: Core | `nikaia test --filter N --bless` does not create a missing `.stderr`; write it once with `nikaia check tests/N.nika 2> tests/N.stderr` from `tests/compiler`.
   - Fact: Lowering and lower-std | A prover change can add a line to `crates/nikaia-std/src/compiler/nikaia.proofs` during `lower-std`; commit it with the lowered files.
7. **Next builder in this area.**
   - Fact: Ledger and bounds proofs | A claim left unwalked gets NK1300 "doesn't look yet" from `hold_unreached` (`prover_passes.nika`); claims inside nested blocks are reached only through `prover_blocks_in` (`prover_walk.nika`), so a missing form is added there (literal forms added 2026-12-06, commit 1a9990a1).
   - Fact: Ledger and bounds proofs | A rule literal is rewritten by `tr_checked_literal` (`type_rules.nika`) into `{ assert(..); Lit }`, or `{ let slot = Lit; assert(..); slot }` when its fields are not plain names or literals; `prover_claims_then_value` accepts both shapes.
