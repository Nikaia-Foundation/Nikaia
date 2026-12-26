1. **What cost the most:** the struct shape. My first fix for `stored_arguments` handled a `String` source. It did not handle `N { raw: ... }`, because a struct literal does not count as a holder and a whole struct is not a lent origin. My first broad rule then added keeps to `check_compare` and `fold_bound`. It also changed the public `fb_index` signature, so I had to narrow the rule and run a second full cycle of about 10 minutes. On top of that, an interruption killed one background cycle.
2. **What I looked up:** in `buffers.nika`, how `call_origins`, `made_arguments`, `stored_arguments`, `flow_into`, `walk.holders`/`struct_made_by` and `lent_origins` fit together. The brief could have named `stored_arguments` and its `made_in_the_call` gate as the place to look. I also looked up the `"place:source"` format of `contract.stores` (ADR-tether-v1 D27).
3. **Checks:**
   - Ran:
     - probes a–f on the old and new binary;
     - lower-std, then a fixpoint rebuild until stable;
     - the related tests (113 passed);
     - the new test on `$NIKAIA_OLD`, where it failed with NK1343;
     - `nikaia test --std --filter buffers`, fmt, clippy and `pre-push.nika`.
   - Wasted:
     - The `--std --filter buffers` run matched 0 tests.
     - My first fails-before run still had `ref` on the parameter, so I ran it again.
     - Both `$NIKAIA_OLD run` calls inside `tests/compiler/tests` were refused, because the file is not the project's entry point; I copied the file to the scratchpad to run it.
4. **One change:** builder.md should say that after a fix in `buffers.nika`, any lowered file other than your own that changes in the fixpoint signals a rule that is too broad. Judge it before rebuilding, by checking for changes to `__keep` and to `pub fn` signatures.
5. **What the issue lacked:**
   - `rules-gap`: the issue gave no suspected cause and no starting function. The cause turned out to be `stored_arguments`, which only keeps arguments made in the call.
   - `rules-gap`: the issue only had the `String` shape. The struct-field shape `N { raw: ... }` fails for its own reason, missing struct-literal holders.
   - `knowledge: Lowering | in buffers.nika, a struct literal does not count as a holder in walk.holders; only struct_made_by (a call) counted until #2815.`
6. **Traps:**
   - `Fact: Core | $NIKAIA_OLD run FILE refuses a file inside tests/compiler/tests (it is not the project's entry point); copy it to the scratchpad to see its old-binary output.`
   - `Fact: Core | nikaia run scripts/probe.nika refuses paths outside the working directory; run scratchpad probes with target/fast/nikaia run FILE instead.`
   - `Fact: Lowering | a buffers.nika rule that adds keeps for callees whose borrows are unknown rewrites unrelated lowered files (check_compare.rs, fold_bound.rs) and public signatures (fb_index); gate it on the contract's borrows/stores.`
7. **Topic section:** none named, and I measured no figures.
   - `Fact: Views and keeps | the keep planning for mut-parameter stores lives in buffers.nika: call_origins → made_arguments → stored_arguments → flow_into, with held_whole and struct_made_here (2026-12-01, 817fe5ec8).`
