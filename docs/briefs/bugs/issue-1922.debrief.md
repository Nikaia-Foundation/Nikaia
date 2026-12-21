1. **Most turns:** working out how a view of a call's result reaches the buffer plan. That meant reading `buffers.nika` (about 6300 lines): `origins_of`, `method_origins`, `decide_source` and `flow_into`. Then I found that any new `Source` variant needs a match arm in the Rust mirror `crates/nikaia/src/contracts/keep.rs`.
2. **Looked up:**
   - The plan types (`Source`, `KeepAt`, `BufferWalk`) and how `plan.calls` keys are built (`clone@<node>`).
   - The emitter's lookup pattern (`copy_keep`) and `emit_stmt_put_call`.
   - That `contracts/keep.rs` converts every `Source` variant by hand.

   The brief could have pointed to `Source::Copy` / `copy_keep` as the pattern to follow.
3. **Checks run:**
   - Probes p1–p4 on the old binary.
   - The 3 new tests on the old binary (each failed with NK1343) and with the fixed compiler under `--both-settings`.
   - Ten `--filter` groups, about 350 tests.
   - lower-std fixpoint, `cargo fmt`, clippy on nikaia-std, pre-push.

   Wasted: one `nikaia run` on a test file (only `nikaia test --filter` runs it), and the second build to confirm a fixpoint that was already reached.
4. **One change:** the brief should name the plan-to-emitter pattern for "a buffer a statement makes at a node": `Source::Copy`, its key in `plan.calls`, and the `copy_keep` lookup. It should also warn that a new `Source` variant forces Rust in `contracts/keep.rs`.
5. **What the issue lacked:**
   - `knowledge: Lowering | the plan only knows calls the emitter holds if buffers.nika mirrors emit_core_hold_chain_base; a call returning owned text has no origins, so a view of it never escapes.`
   - `rules-gap`: the issue did not say whether a new `Source` variant was acceptable, given the Rust mirror.
6. Fact lines:
   - `Fact: Lowering | A new variant of buffers.nika's Source or KeepAt needs an arm in the Rust mirror crates/nikaia/src/contracts/keep.rs (source_from, at, named); reuse Source::Copy with its own plan.calls key (decide_source files Copy under id.1) to stay Nikaia-only.`
   - `Fact: Core | A tests/compiler/tests program runs only through nikaia test --project tests/compiler --filter NAME; nikaia run on the file refuses it.`
7. Topic facts:
   - `Fact: Keeps and tethers | buffers.nika walks the plan (origins_of, decide_source), emit_keeps.nika looks keeps up by (statement, key) in plan.calls, emit_core_reads.nika emit_core_hold_base writes the hold; keys are callee, callee#i, clone@node, held@node (d39798fe, 2026-12-05).`
   - `Fact: Keeps and tethers | the compiler-test filters keep (184), held (15) and hold (43) cover the hold and keep paths; together they passed in about 10 minutes at d39798fe, 2026-12-05.`
