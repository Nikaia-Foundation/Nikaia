1. **Most time:** three build cycles of `lower-std` plus build, about 10 minutes each. The second cause showed only after the first fix was built, because I didn't probe the issue's shape over a `String` on HEAD's binary first. That one probe would have saved a cycle.
2. **Looked up:** how winnow-grammar decides that a rule is lexical (an upper-case first letter, `model.rs`) and that a syntactic rule skips whitespace at its start (`first_bytes.rs`). I also looked up where `here`'s helper rule is written (`emit_grammar.nika` `emit_here_rule`).
3. **Checks:** the probes on `$NIKAIA_OLD`, the two new tests run before and after, the `grammar`/`here`/`stream` filters, `pre-push`, the fixpoint `lower-std`, and the two failing expectations re-run on HEAD's binary. Partly wasted: running `a_stream_grammar` and `stream` both before the broad `grammar` filter, which mostly covered them.
4. **Change to builder.md:** "Before the first cycle, run the issue's probe on HEAD with valid input and with a `String` input too, so a second cause shows before you build."
5. **Issue:**
   - `broke I7`: the Found traced only the `stream_bytes` gate. The probe also failed for a second, untraced cause: the lower-case `__nikaia_here` helper skipped whitespace, so `until("\n") p:here "\n"` failed even over a `String`.
   - `knowledge: Lowering and lower-std | the compiler's own parser_grammar uses here, so a change to how here lowers relowers parser_grammar.rs and needs a fixpoint build`.
6. Traps:
   - Fact: Lowering and lower-std | A grammar template rule the emitter writes (`__nikaia_span`, `__nikaia_count`) is syntactic when its name starts lower-case, so winnow-grammar skips whitespace at its start; a rule that must consume nothing needs an upper-case name (`NIKAIA_HERE`).
   - Fact: Probes | A probe of a `@stream` grammar fault is run once over a `String` entry too: a failure there is a grammar or emitter fault, not a stream one.
7. Work area:
   - Fact: none (no topic section named; no figures measured).
