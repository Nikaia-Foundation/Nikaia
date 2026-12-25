1. **Cost:** waiting on `lower-std`. Three refused slips each took a run of up to 4 minutes, then came two full cycles, one more for the split commits, and about 15 minutes of pre-push. The lost keep in `?? return f()` cost about 8 turns.
2. **Looked up:** where D21 lives now (ADR-database-v2, not ADR-299), how a build-time grammar run is routed (`check_host.nika`, `build_eval.nika`, `grammar_run.rs`), and that the emitter, not the checker, says "isn't an entry".
3. **Checks:** the new tests on the old and new binary, the filters grammar, comptime, fmt_ and stream, 160 `it` tests, clippy, the specification diff and pre-push. Wasted: `--bless` without an existing `.stderr`, and `nikaia fmt` on whole files, whose foreign hunks I removed by hand (one removal briefly put old code back into mine).
4. **One change:** `builder.md` should say how to split lowered files over several commits, since `commit.nika` refuses them without a matching `lowered.rs`.
5. **Issue lacked:**
   - `broke I5`: no probe of a package's grammar at build time; `comptime X = lib::Two::b("4")` was NK1127, and `dsl pkg::G::r` needs it.
   - `wrong I7`: it cites ADR-299 D21, which is ADR-database-v2 D21 now.
   - `knowledge: Lowering | A block over a grammar is checked as the comptime call G::entry("text") and recorded in facts.dsl_values by the block's node.`
6. **Traps:**
   - Fact: Shared checkout | Each commit with lowered files needs its own `lowered.rs`: run `lower-std --sysroot COPY/crates` on a `git archive HEAD` copy plus that step's sources, stage that file with `git update-index --cacheinfo`, and list it under `Partial:`.
   - Fact: Core | `nikaia test --bless` records a refusal only where the `.stderr` file already exists, so create it empty first.
   - Fact: Lowering | `lower-std` stops at the first refused file, so check new code in a small probe first.
7. **Next builder, grammars at build time:**
   - Fact: Grammars at build time | Key files are `check_core_comptime.nika` (`check_core_dsl_named`), `build_eval.nika` (`bt_call_expr`), `check_host.nika` (`host_runs_a_grammar`) and `crates/nikaia/src/grammar_run.rs`.
   - Fact: Grammars at build time | Check with `nikaia test --filter grammar` in `tests/compiler`: 165 passed on 2026-12-24, on the tree committed as cc9b3804.
   - Fact: Grammars at build time | A body with a colon directly before a name, such as `{"a":true}`, is still taken as a statement and never reaches the grammar (cc9b3804, 2026-12-24).
