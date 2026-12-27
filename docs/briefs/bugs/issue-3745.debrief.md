1. **Most time:** waiting on the build-and-lower round and on pre-push's expectations step (990 tests), about 10 minutes each. Two edits to the new code were refused by `lower-std`: NK1205 (matching on a nullable `Callee?`) and NK2105 (reusing `plain` after `??` had taken it). Each cost a short round on the old binary.
2. **Looked up:** the brief named `throws.rs`, but the real resolution sits one level down, in `calls.nika` `callee_of` (reached through `sync.rs` `reached`). Finding it took three reads. I also had to find the checker's rule, `check_core_call_within_at`, to copy it.
3. **Checks run:** both probes on the old and new binary, the second `lower-std` (lowered files unchanged), four test filters with both settings, the new test on the old binary (it failed there), pre-push with expectations, and `cargo test --lib calls::`. Wasted: `cargo test --lib calls::` ran 0 tests (that module has no Rust unit tests), and so did one empty read of a background output file.
4. **One change:** the brief or `builder.md` could say that call resolution for every analysis (throws, sync, panics) is `calls.nika` `callee_of`, so a "wrong callee" defect is fixed there.
5. **The issue:**
   - `wrong I7`: it suspected `throws.rs` `reached`/`contribution`; the lookup actually happens in `calls.nika` `callee_of`, which those functions call.
   - `knowledge: Core | the checker turns a within: call into its X(within) entry in check_core_call_within_at, and calls.nika callee_of must apply the same rule.`
6. **Traps for the next builder:**
   - `Fact: Lowering and lower-std | In a compiler .nika, matching on a Callee? needs a non-null binding first (let r = x ?? return y), or it is NK1205, and x cannot be used after that ?? (NK2105).`
   - `Fact: Core | nikaia test --known moves a known test into tests/ but keeps its "// Known defect:" first line, so rewrite that header by hand before committing.`
   - `Fact: Probes | A test program can read standard input from a NAME.stdin file beside it, which suits io::read_line probes.`
7. `Fact: none` (the brief named no topic section, and none fits this work).

One claim in my report is not checked: I wrote that `sync.nika`'s direct `callee_named` calls ignoring `within:` are harmless "while both entries pause alike", but I did not verify that the two entries pause the same way.
