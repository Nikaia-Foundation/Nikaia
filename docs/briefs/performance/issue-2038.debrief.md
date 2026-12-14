1. **Most time:** the fresh fast build (about 2 minutes), because the binary predated a merge. After that it was one wasted probe round: I set `NIKAIA_WRAPPER_TRACE=1`, which writes to a file named `1` instead of switching tracing on.
2. **Looked up:** how the trace works (`project_settings_trace` appends to a file path), where the run cache lives (`~/.cache/nikaia/run/<stem>-<key>/target/nikaia/gen/`), and the ADR-300 D9/D10 text on the abort table.
3. **Checks:** the build (needed); the alternating probe with a trace file (decisive); the diff of the two rustc store `.d` files (ruled out env-dep and input differences); the diff of the generated `slot.rs` for each spelling (found the cause). Wasted: the first probe loop with `=1`, and grepping `.d` files for `env-dep`.
4. **One change:** in the facts' Probes section, say that a cache-miss question is settled by diffing the generated `target/nikaia/gen/<name>/<name>.rs` between the two runs. That would have found the cause in about 3 turns.
5. **What the issue lacked:**
   - `wrong I7`: it suspected the lowering cache key; the spelling actually reaches the generated Rust through the ADR-300 D9 abort table.
   - `broke I5`: it gave no expected output from an ADR. ADR-300 D10 shows aborts under the path as given, which turns the fix into a design choice.
   - `knowledge: Probes | NIKAIA_WRAPPER_TRACE takes a file path to append to; its "lowered" line means the wrapper ran, not that the lowering cache missed.`
6. **Facts for the next builder:**
   - `Fact: Probes | NIKAIA_WRAPPER_TRACE=PATH appends one line per wrapper call to PATH (a value of 1 creates ./1 in the checkout); "lowered" is written on every wrapper call, cache hit or not.`
   - `Fact: Probes | a loose file's generated Rust is ~/.cache/nikaia/run/<stem>-<key>/target/nikaia/gen/<stem>/<stem>.rs; diff it between two runs to see why Cargo rebuilt.`
