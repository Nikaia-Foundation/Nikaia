1. **What cost the most:** the two background waits, first the lower-std/build cycle and then `--both-settings` on the wasm tests. On the work itself, the draft's grammar test expected the wrong output (`ab 1` parses), and its exports expectation had not been updated for the decision of #4267 (imports: 0, and no `__getrandom_v03_custom` export).
2. **What I had to look up:** the signature of getrandom 0.3's custom backend (in `~/.cargo/registry`), how the unsafe-crate CI job lists its crates (`stage.yml` globs `crates/unsafe/*/`), and what the winnow-grammar built-in `ident` accepts (`frame.rs`: letters and digits). The brief could have given me the last two.
3. **Checks run:**
   - The `wasm_library_` filter run in both settings, the fails-before run on `$NIKAIA_OLD`, `check-unsafe-crates.sh` on host-random, and a wasm32 clippy run with the custom cfg.
   - `cargo clippy --all-targets`, `it contracts::`, and `pre-push` twice.
   - Wasted: the second `pre-push` ran the expectations step again, and it was already known red on two tests from `develop`.
4. **One change to save the most:** builder.md could say that a run continuing a `wip/*` draft runs the draft's tests first, before reading or editing anything. The two wrong expectations would then have shown in the first minutes.
5. **What the issue lacked:**
   - `wrong I5`: the *Done when* says every wasm32 library "imports exactly `env.nikaia_random` and nothing else". It does not say that the module also exports `__getrandom_v03_custom`, which follows from the #4267 decision and changes the exports line of `wasm_library_exports_its_entry_points`.
   - `knowledge: Core | winnow-grammar's built-in ident accepts any alphanumeric start (frame.rs), so "1" is an ident; a "not parsed" test input needs punctuation.`
6. Facts for the next builder:
   - `Fact: Core | pre-push's expectations step is red on let_moved_read_again and a_moving_field_taken_out_of_a_parameter_still_keeps_it on $NIKAIA_OLD at 0c1d15a4c (2026-12-20); not a change's fault.`
   - `Fact: Core | check a new crates/unsafe crate that holds code only on wasm32 with RUSTFLAGS='--cfg getrandom_backend="custom"' cargo clippy --target wasm32-unknown-unknown; the stock script checks only the empty host build.`
7. Facts for the work area:
   - `Fact: WebAssembly | every wasm32 library imports env.nikaia_random and exports __getrandom_v03_custom (host-random, #276, 24bc07d7, 2026-12-20); a test that instantiates the .wasm without the .js must supply the import.`
   - `Fact: WebAssembly | the tests are nikaia test --both-settings --project tests/compiler --filter wasm_library_ (8 programs, all green at 24bc07d7, 2026-12-20); getrandom 0.2 (from ring) builds on wasm32 too.`
