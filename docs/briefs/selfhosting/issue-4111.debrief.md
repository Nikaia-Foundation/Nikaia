1. **Most cost:** working out how the ledger round-trips a receiver. I had to read `ledger.nika` `receiver()`/`spell` and `ledger_text` to learn that `ref mut self` comes from `FnContract.mutates`, not `Signature.mutable`. That took one rebuild. My summary from the earlier context also wrongly said `Fun.body` had been added, which cost one `lower-std` round.
2. **Looked up:**
   - the `Ledger` trait/impl fields and how `contract_text` renders them;
   - `Notes` and how main.rs counts them as `promises`/`proposed`;
   - closure syntax (`fn(x) { .. }`);
   - running one test program (`--filter` together with `--project`).
3. **Checks run:**
   - `lower-std` and build cycles (4);
   - new tests with `--bless`, and fails-before on `$NIKAIA_OLD`;
   - test filters describe, rust_trait, own_rust, surface;
   - `it described_entries::`, `rust_signatures`, clippy, pre-push.

   Wasted: `nikaia test --filter surface` without `--project` (none of these files has a test block), and the first `nikaia test NAME` (a positional filter is refused).
4. **One change:** the brief could name the files every describe-trait change touches: `rust.nika` grammar, `surface.nika`, `describe.nika`, `ledger_text.nika`, `describe.rs` `draft`. It could also say that `RustItem` is matched in `crates/nikaia-compiler/tests/rust_signatures.rs`, so a new variant breaks clippy.
5. **What the issue lacked:**
   - `knowledge: Lowering | a method entry's receiver is Signature.params[0] = ("self", Ty::Named{owner}) and `ref mut self` is FnContract.mutates = true`;
   - `rules-gap`: the issue said "per public trait" without weighing it against rust-boundary D1's "what the program writes";
   - `knowledge: Core | Notes.about_a_function entries are counted as Send questions in describe's summary, so other notes need their own field`.
6. **Traps:**
   - `Fact: Core | scripts/check-adr-refs.nika reads decisions only from `## D<n>` headings, so citing ADR-rust-traits-v1 or ADR-associated-types-v1 turns pre-push adr-refs red already on HEAD.`
   - `Fact: Lowering | a new RustItem variant breaks crates/nikaia-compiler/tests/rust_signatures.rs (non-exhaustive match), seen only under clippy --all-targets.`
   - `Fact: Core | `nikaia test` takes no positional filter: one program runs with `--project tests/compiler --filter NAME`.`
7. **Same work area:**
   - `Fact: Describe (new) | key files: rust.nika (grammar Rust), surface.nika (Surface, traits/impls), describe.nika (drafted, traits_of, method_entry), ledger_text.nika (contract_text), crates/nikaia/src/describe.rs draft; tests describe_drafts_* (2026-12-19, 4faa84f38).`
