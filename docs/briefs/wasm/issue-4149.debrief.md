1. **Most turns:** finding out that cexport is given `settings.words.target`, which holds the word written in the manifest (`wasm32-unknown`), not the triple. That cost a full lower-std/build cycle before the module mode worked. Second was finding the `_shutdown` trap: `rt::start` installs the I/O threads, and their drain calls `Instant::now`, which traps on wasm32-unknown.
2. **Looked up:**
   - The `?.field.method() ?? []` chain is refused (NK1125/NK1205); the `?? continue` form is what works.
   - `nikaia check` needs a FILE argument.
   - The Duration constructor is `1.millis()`.
   - The `callee_named` signature.
   - The generated ABI of `count_lines` and `greet`, read from `target/nikaia/gen/<pkg>/<pkg>.rs`.
   - `[build.<target>]` profiles already existed.
3. **Checks run:**
   - lower-std, build and fixpoint cycles.
   - The 3 new test programs, plus fails-before runs on 4bbba0584.
   - Targeted `it` tests, `--lib emit::`/`project::`, orchestrator `--lib`, two native c-library tests, clippy, pre-push.
   - **Wasted:** one bless that recorded clap's error, before I added the FILE argument; and one cycle with a String/Text mismatch that `cargo check` would have caught sooner.
4. **One change:** a line in the brief saying "`words.target` is the manifest word; compare it to `Target::name()` or parse it, never to `triple()`". The second most useful would be "a wasm `_init` reaches `rt::start`, which installs the I/O threads".
5. **What the issue lacked:**
   - `knowledge: Lowering | ParsedView/Ledger lookups cannot chain `?.f.m() ?? x`; bind with `?? continue` first.`
   - `rules-gap`: the issue names `.stderr` tests for NK1404, but a test program cannot pick its target, so the refusal has to come from a child `nikaia check` in a scratch project.
   - `wrong I7`: *To build* item 2 orders "the profile from `[build.wasm32-unknown]`" as if it were missing; it was already built.
   - `rules-gap`: there is no rule for a test that depends on an external tool (node). A skip line makes the `.stdout` differ on a machine without node.
6. **Traps for the next builder:**
   - `Fact: Core | `Settings.words.target` holds the manifest's word (`wasm32-unknown`), not the triple; use `settings.build.target` or match both `name()` and `triple()`.`
   - `Fact: Core | `nikaia check` takes the `.nika` FILE as a required argument; a child run without it prints clap's error and a bless records it.`
   - `Fact: Core | `nikaia-std` `rt::start` installs I/O threads fail-closed; on wasm32-unknown their drain trapped on `Instant::now`, now cfg'd out (0e3086d9).`
7. **Work area (WebAssembly):**
   - `Fact: WebAssembly | node at /opt/node22/bin/node and rustup's wasm32-unknown-unknown are installed (2026-12-19).`
   - `Fact: WebAssembly | to list a module's imports and exports, use node's `WebAssembly.Module.imports`/`exports` (2026-12-19).`
   - `Fact: WebAssembly | vcfcheck.wasm (dev profile) has 0 imports and exports memory, _alloc, _free, _init, _shutdown, _last_error and the entry points (2026-12-19, 0e3086d9).`
   - `Fact: WebAssembly | the code is in cexport.nika (cx_module_buffers), check_extern.nika (ext_memory_only, NK1404), project_drive.nika (`library:` line), project.rs (CrateKind::WasmLibrary).`
