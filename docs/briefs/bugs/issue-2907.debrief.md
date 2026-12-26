1. **Most turns:** finding everything that reads the old spelling, after the fix was built. Two describe `.stdout` files and Rust assertions in three `it` files showed up one at a time, because I ran the modules one by one instead of grepping all tests for `keeps =` / `-> ref(` first. Second was a slip in `whole_view` (it dropped the space before `->`), which cost a whole `lower-std` cycle.
2. **Looked up:** the internal readers of `ref(` (`ty.nika:969`, `pointed_into`, emit_function/keeps/views reading `returns`), which showed the reader has to translate `from` back. I also checked that the describer writes through `spell`, and that `keep` has no `mut` form.
3. **Checks:** the fails-before run on the old binary, `--both-settings` on the touched tests, the `it` modules, clippy, pre-push and the `lower-std` fixpoint. Wasted: three separate reruns of `describing::` to find failing assertions one at a time, and a `--lib ledger` unit run that holds 0 tests.
4. **Change that would save most:** builder.md: "a change to a writer's output: first grep `tests/compiler/tests/*.std*` and `crates/nikaia/tests/it/*.rs` for the old text, then fix all hits in one pass."
5. **What the issue lacked:**
   - `rules-gap`: it did not say that `describe` shares the writer, so describe tests and Rust `it` assertions would change too.
   - `knowledge: Ledger and bounds proofs | the reader must map `T from a` back to `ref(a) T`, since the compiler reads `ref(` internally.`
   - `rules-gap`: it did not say whether the `returns` path key (`left: ref(a)`) is in scope. I filed it as a Found.
6. **Facts (traps):**
   - `Fact: Ledger and bounds proofs | `nikaia describe` writes through ledger.nika's `spell`, so a change to the ledger spelling also changes the describe .stdout files and `it/describing.rs`.`
   - `Fact: Core | `lower-std` rewrites `crates/nikaia-std/src/compiler/nikaia.proofs` (a proof cache); the driver commits its drift, so leave it out of your Files.`
7. **Facts (work area):**
   - `Fact: Ledger and bounds proofs | the signature writer is `spell`, the reader is `spelled_signature` (ledger.nika), called from `spelled_of` (ledger_text.nika); the tests are a_pub_keeps_or_source_change_warns, describe_reads_*, it/ledger_spelling.rs.`
   - `Fact: Ledger and bounds proofs | since 76dc3e99 (2026-12-02) the ledger writes `-> T from a | b` for a whole-view result and `keep p` for a kept parameter, but nested views and the `returns` key are still `ref(...)`.`
