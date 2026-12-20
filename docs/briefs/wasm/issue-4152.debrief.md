1. **Most cost:** splitting the checker so it builds both ways. `extern` methods draw NK1238 in a program, and the handle must sit in `src/main.nika`, so the shared `Counts` went into a second file. Second was tracing the stray warning "Unused variable: `command`" back to child-usage `cap.rs:68` and `translate_units`. I did not fix it.
2. **Looked up:**
   - ADR-284 D5: a handle must be a `pub struct` of the entry file.
   - NK1238: `extern` is refused without `artifact = "c-library"`.
   - Where the build writes its output: `target/nikaia/c-library/<pkg>.{wasm,js,d.ts}`.
   - That page-examples checks guide blocks with no manifest.
   - `..=` is refused (`a..b` already includes `b`).
3. **Checks:**
   - Ran: the new test with `--bless` and with `--both-settings`; the guide's blocks built and run by hand (Node streaming 52 chunks); page-examples regenerated; pre-push twice; a `cargo check` of child-usage for wasm32.
   - Wasted: the stdin-refusal probe, which hit a different refusal (a `throws` entry point is not exported yet), and two fresh builds meant to reproduce the warning.
   - **Correction to my report:** its first `Found:` names the `twice` package as the probe, but that package built clean today, even from an empty `target/`. The warning shows only on a build that recompiles child-usage, which I could not force. The shapes that did show it were the `linecheck` builds earlier in this run.
4. **Brief change:** say that a package meant to build both as a wasm library and as a native program must keep its shared logic in a file without `extern`. The entry file holds only the handle.
5. **What the issue lacked:**
   - `knowledge: Lowering | An extern handle must be declared in src/main.nika, and extern is refused (NK1238) in a native program, so shared code goes in a separate file.`
   - `rules-gap`: the issue did not say that page-examples will record a library block as refused.
6. **Traps for the next builder:**
   - `Fact: Core | Nikaia has no ..=; a..b already includes b.`
   - `Fact: Lowering | A wasm c-library build that recompiles child-usage prints its unused `command` warning at an unrelated user .nika line (translate_units ignores the span's file).`
   - `Fact: Core | tests/page-examples checks guide blocks with no manifest, so a c-library block is recorded as NK1238.`
7. **Same work area:**
   - `Fact: WebAssembly libraries | the test is tests/compiler/tests/wasm_library_reads_a_file_in_chunks.nika; run it with nikaia test --both-settings --project tests/compiler --filter wasm_library_reads (1 passed, 2026-12-20, 2e5e8e97).`
   - `Fact: WebAssembly libraries | the guide's checker counted a 200000-record file streamed in 52 chunks via Node 22 openAsBlob().stream() (2026-12-20, b0d8b618).`
