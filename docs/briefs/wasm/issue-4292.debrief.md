1. **Most cost:** the first background cycle built on a stale lowering, so I ran the whole cycle again and checked the fixpoint by md5. The next biggest cost was a few rounds of NK2105 and missing match guards in `cexport_wasm_js.nika`.
2. **Looked up:**
   - ADR-284 D9, D19, D24, D35 and ADR-055 D3.
   - How `library::run` and the ticket are emitted in `cexport.nika` (`cx_wrapper`).
   - Where the `.js` glue text lives (`cexport_wasm_js_text.nika`).
   - The `cfg` the wasm target uses.
   - The `extern fn` forms the probe needed: `ref String`, bare `throws`, an `impl Error`.
3. **Checks:**
   - Useful:
     - the new test on HEAD's binary, where it failed;
     - `--filter wasm`, 13 passed;
     - the two native c_library `it` tests;
     - clippy;
     - check-unsafe-crates;
     - pre-push, where two tests were red and I checked them on HEAD's binary.
   - Wasted:
     - `cargo check -p nikaia-std --target wasm32-unknown-unknown`, which fails on getrandom;
     - the first stale cycle;
     - three probe builds that failed on syntax unrelated to the issue.
4. **One change:** builder.md should say that wasm Rust in `nikaia-std` is checked only through a library build (`nikaia build` with `target = "wasm32-unknown"`), never with `cargo check --target`.
5. **What the issue lacked:**
   - `knowledge: Core | a pausing wasm entry needs both imports and exports beyond the clock (env timer, <prefix>_wake, a done callback), and the supervisor's comment fixed their names only in prose.`
   - `rules-gap`: the issue did not say whether a buffer, String or list result across a pause is in scope. I refused it in the `.js` and filed it as a Found.
6. Facts:
   - `Fact: Core | cargo check of nikaia-std for wasm32-unknown-unknown fails on getrandom 0.2 without "js"; check wasm-only Rust by building a wasm32-unknown c-library package.`
   - `Fact: Syntax gaps | Nikaia has no match guards (Pat if c =>), and a value given to ?? is moved, so a later read draws NK2105; branch with a bool instead.`
   - `Fact: Core | the c-library export takes text in as ref String, not String; throws takes no error type, and a thrown enum needs impl Error.`
7. Facts:
   - `Fact: WebAssembly libraries | key files: cexport.nika (cx_wrapper, cx_hosted), cexport_wasm_js.nika (entry, imports), cexport_wasm_js_text.nika ($callAsync/$done/$timer), nikaia-std rt/hosted.rs, unsafe/host-clock; probe with tests/compiler/tests/wasm_library_awaits_a_sleep.nika (2026-12-20, 949079a1).`
   - `Fact: WebAssembly libraries | let_moved_read_again and a_moving_field_taken_out_of_a_parameter_still_keeps_it fail in pre-push expectations on f383f2ee's binary, unrelated to wasm (2026-12-20).`
