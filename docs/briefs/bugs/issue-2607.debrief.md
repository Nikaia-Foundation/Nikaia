1. **Most time:** waiting on the cycle. The keeps change made the old binary's `lower-std` run long, and the build and second `lower-std` came after it. Finding the cause took about 8 turns. The step that settled it was comparing the positional form with the option form on `$NIKAIA_OLD`: the positional one passed, which pointed at how options are gathered.
2. **Looked up:** where the checker decides an option moves (`check_core_call_options_handed_over`, then `lowered_options`/`lends_option` in `lends.nika`, then `contract.keeps`). Also where `keeps.nika` builds its `options` set, in `keeps_uses_of` near line 2820. The issue only said "kept_by uses in keeps.nika".
3. **Checks run:** the probes on `$NIKAIA_OLD`, one cycle, the new test with `--both-settings`, the option/keep/lent filters (364 tests), the one test that uses `OptionBeside`, and pre-push. None were wasted, though the filters partly overlap.
4. **One change:** in builder.md, say that a change to `keeps.nika` rewrites the tests library's `tests/compiler/nikaia.contracts`. That file must be reviewed and committed with the change. I nearly left it out as noise from the test run.
5. **What the issue lacked:**
   - `broke I7`: the cause was "suspected … cause unknown" with no check that would settle it. The check was "a positional `String?` works", which would have split the shapes at once.
   - `rules-gap`: the issue merged two causes (`??` on an option, and `?.bytes` on any `String?`) into one Found line.
   - `knowledge: Core | A shape that fails as an option should be run as a positional parameter too: if only the option fails, the cause is in the code that gathers options, not in the shape.`
6. Trap lines:
   - `Fact: Lowering and lower-std | In keeps.nika, keeps_uses_of builds the parameters set from args and config, but options, lent and fields from args only, so a rule that works for a positional parameter can miss a named option.`
   - `Fact: Lowering and lower-std | A keeps rule change rewrites tests/compiler/nikaia.contracts during test runs; check the diff and commit it with the change.`
7. Work-area lines:
   - `Fact: Ledger and bounds proofs | Whether an option moves is decided by lends.nika lends_option (from contract.keeps) and checked in check_core_call.nika check_core_call_options_handed_over (NK2105); 2026-11-29, ec494e37.`
   - `Fact: Ledger and bounds proofs | The tests library ledger (tests/compiler/nikaia.contracts) is the quickest place to see what a keeps change moves; 2026-11-29, ec494e37 dropped keeps = ["m"] from OptionBeside::counted.`
