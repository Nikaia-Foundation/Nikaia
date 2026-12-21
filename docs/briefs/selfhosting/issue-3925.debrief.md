1. **What cost the most:** tracing why the port could not be called from `sync` code. First NK2202, then a walk through the port to find the functions that lacked `sync`, then NK1343 from rustc, and then narrowing that down to the `sync(f)` method-lowering defect (probes a.nika and c.nika). After that, a full lower-std/build cycle that ended on a push I had no right to make.
2. **What I looked up that the brief could have given me:**
   - The port's API (`tokens`, `macro_blocks`, `grammar_impl`) and that none of it is `sync`.
   - That the whole emitter is `sync throws`.
   - Where `grammar! {` is written: `emit_grammar_over` and the close in `emit_grammar_body`.
   - The `use winnow_grammar::grammar;` preamble sites.
   - That `ToolsManifest` already fetches git dependencies.
3. **Checks:**
   - Useful: the port run on emitted grammars; the scratch consumer q; the minimal probes; the new test on the old and new binaries; the `sync` filter run (252 passed); clippy; pre-push.
   - Wasted: the emitter edit and half of the build cycle. The second lower-std ran with the emitter change in place before I knew the push would fail.
4. **One change:** builder.md should say that a builder cannot push to winnow-grammar (proxy 403). A brief whose pin needs a port change should ask the supervisor to land that change first.
5. **What the issue lacked:**
   - `broke I5`: no probe that calls the port from a `sync` function. That probe shows NK2202 in one turn.
   - `rules-gap`: no rule asks an issue that pins an outside repository to say whether the pin already serves the consumer as it is.
   - `knowledge: Core | A builder session has no push access to keywan-ghadami/winnow-grammar; a change there goes to the supervisor as a patch.`
6. **Traps for the next builder:**
   - Fact: Core | A builder session cannot push to keywan-ghadami/winnow-grammar (proxy 403), so a port change is handed to the supervisor as a patch.
   - Fact: Lowering | Code in another package can call only functions that declare `sync`, and the emitter is `sync` throughout, so every port entry point it calls must say `sync` (else NK2202).
   - Fact: Lowering | Running a dependency package's `nikaia run`/`check` rewrites its nikaia.contracts and nikaia.proofs; restore them or commit them on purpose.
7. **For the same work area:**
   - Fact: Grammar expansion | `emit_grammar_over` writes `grammar! {` and `emit_grammar_body` (around line 889) closes it; a backed-out expansion design is in #3925's comment (2026-12-19, efb5e43b).
   - Fact: Grammar expansion | The port at 831e1c2 plus local commit 1b34c1b expanded the two emitted grammars of grammar_a_rule_takes_a_type in about 5.7 s wall time (2026-12-19, HEAD ea76e90f9); not measured with callgrind.
