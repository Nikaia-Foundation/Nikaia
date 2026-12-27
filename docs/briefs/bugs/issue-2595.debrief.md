1. **Most cost.** The full lower-std/build/fixpoint cycle ran four times, each with an async test pass. Once, the two red #2596 tests forced a detour to prove they were already red at HEAD. A second rerun came after the killed run, when HEAD had moved. The first lone-reader fix was too broad and broke a gated test, which cost another cycle.
2. **Looked up.**
   - The checker/emitter chain for D8: `check_async_binding`, the `Expr::Async` check, `emit_async_binding`, `emit_async_joins`, `emit_arg_a_shared_read`.
   - The `task::Read` semantics in `group.rs`.
   - The brief could have named these files and functions.
3. **Checks run.**
   - `lower-std` fixpoint cycles; useful.
   - `test --both-settings --filter async`; useful, it caught the gated regression.
   - Old-vs-new `lower` diff; useful, it proved #2596 was red at HEAD.
   - pre-push and the commit dry run; useful.
   - Wasted: the cycle the kill interrupted, and `probe.nika` refusing a scratchpad path.
4. **One change.** builder.md should say: before blaming your change for a red test, `nikaia lower` the test with `$NIKAIA_OLD` and with the new binary and diff the two outputs. This takes seconds and replaces a stash or rebuild.
5. **What the issue lacked.**
   - `knowledge: Core | the D8 sharing decision is made in check_core_stmt.nika check_async_binding and read by emit_core_args.nika emit_async_binding/emit_arg_a_shared_read.`
   - `rules-gap`: the issue did not say that the sibling #2596 tests were red at HEAD.
6. **Traps.**
   - `Fact: Core | scripts/probe.nika refuses a file under the scratchpad; copy probes under target/<brief>/ first.`
   - `Fact: Core | nikaia lower FILE writes FILE-stem.rs (p.nika → p.rs), not p.nika.rs, and its cache tells the binaries apart, so old-vs-new diffs are valid.`
   - `Fact: Lowering | a task::Read handle is borrowed by later tasks, so making a lone reader shared breaks gated inner blocks (`__task_N` does not live long enough); keep a lone reader only when its value does not copy plainly.`
7. **Async work area.**
   - `Fact: Async | tests/compiler async filter: 144 passed both settings, 2026-11-28, commit dedbe38c, `target/fast/nikaia test --both-settings --project tests/compiler --filter async`.`
