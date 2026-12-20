1. **Most turns:** The generator itself: about 1,000 lines of Nikaia across the JS runtime and the shapes (records, extern enums, handles, the 256-byte buffer retry). After that, the lower-std cycle: one run re-proved the ledger and took more than 10 minutes. Linking the wasm32 panic hook to the generated `Text` type (`fn(String)` against `fn(Text)`) also cost a rebuild.
2. **Looked up:** ADR-284 D22, D23 and D35, to learn what the `.js` must do over a trap. How the node binding answers `i64` (`number | bigint`): it was in the issue, but I lost it when the context was summarized. That `Lowered`'s `String` in `project.rs` is `Text` and needs `.into()`. Where `<prefix>_init` is written in `cexport.nika`.
3. **Checks run:** the probe packages under node and `tsc --strict`, which found the real gaps; the four wasm tests; the `binding` and `c_library` tests; the nikaia-std and `project::`/`cexport::` unit tests; clippy, fmt, pre-push and the commit dry run.
   - **Wasted:** the first clippy ran before the cycle finished and had to be run again. `cargo test -p nikaia-std --lib abort::` ran 0 tests because the crate has no unit tests. The pre-push digest red came from another agent's files.
4. **Brief change:** Say plainly that `lowered_digest_names_its_set` turns red in pre-push whenever another agent has uncommitted lowered files, and that `commit.nika` fixes the digest when it commits.
5. **What the issue lacked:**
   - `rules-gap`: the issue does not say whether a callback (D21) or pausing (D24) entry point in the `.js` should be refused at build or given a stub that throws. I wrote the stub and reported it as a Deviation.
   - `knowledge: Lowering | in crates/nikaia/src/project.rs, String inside a Lowered struct resolves to nikaia_std::block::Text, so a std String field needs .into()`.
   - `knowledge: Core | the generated library's __nikaia_failed takes nikaia_std::block::Text, so a std hook that calls it must take fn(crate::block::Text)`.
6. **Traps for the next builder:**
   - `Fact: Core | nikaia fmt on a glob in tests/compiler/tests reformats committed tests that develop holds unformatted (wasm_library_exports_its_entry_points.nika); name your own files only.`
   - `Fact: Core | with another agent's uncommitted lowered/ files in the tree, pre-push's lowered_digest_names_its_set is red; commit.nika writes the committed set's digest, so ignore that one red.`
   - `Fact: Lowering | in a throws fn, fs::read_to_string(path, tmp) propagates without ? (a trailing ? is a parse error), and let _ = x is refused with NK1144.`
7. **Work area (WebAssembly libraries):**
   - `Fact: WebAssembly libraries | the generator is crates/nikaia-compiler/src/cexport_wasm_js.nika (shapes, .d.ts) plus cexport_wasm_js_text.nika (the JS runtime with @P@ as the prefix); the panic hook is nikaia_std::abort::report_to_the_caller, set in <prefix>_init (2026-12-20, e4032d51).`
   - `Fact: WebAssembly libraries | to check one, build a probe package and run node /opt/node22/bin/node on an .mjs that imports target/nikaia/c-library/<pkg>.js, then npx --no-install tsc --strict --noEmit on a .ts that uses the .d.ts (tsc 6.0.2, node v22.23.5, 2026-12-20, e4032d51).`
