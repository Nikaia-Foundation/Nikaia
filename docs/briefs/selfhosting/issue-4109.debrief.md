1. **Most turns:** waiting on the build cycle: one cold `lower-std` plus build, then a second build after the clippy `mut` slip. After that, the generic `Parse[I]` case. It failed because my probe description left out `keeps`, so the parameter was emitted as `&I`, and I spent turns in `emit_fn_lends` before I saw the description was the problem.
2. **Looked up:** the format of a crate description and its `.derived` hash (I copied it from `a_described_rust_trait_is_read.nika`). That the emitter's ledger is `self.described` (in `emit_state.nika`). That the library ledger is built in `project.rs` `foreign_library` and gets to `check_impls` through `traits.rs` and `host.rs`. That D6's `name` column is not read anywhere. That `use shapes::Area` is NK1337.
3. **Checks:** the build cycle, the probe matrix on the old and new binaries, the 4 new tests in both settings, the `trait` filter (51) and the `describ` filter (6), unit tests, clippy, fmt, and pre-push. Wasted: the first `cargo test` call (bad filter syntax, it needs `--`), and the `emit_fn_lends` reading.
4. **Change that saves most:** builder.md could say "a `cargo test` filter goes after `--`". The brief could give the test template (`a_described_rust_trait_is_read.nika`) and say that `use` takes only a package name.
5. **What the issue lacked:**
   - `wrong I5`: the probe's `use shapes::Area` draws NK1337.
   - `broke I3`: item 1 asks that a differing signature get "the codes a Nikaia trait impl gets", but no such code exists for parameter or return types.
   - `rules-gap`: D6's `name` column is not implemented, and the issue does not say so.
   - `knowledge: Lowering | A described method's parameter without keeps = [name] is emitted &T, with it T; the description has to match the Rust signature.`
6. Traps for the next builder:
   - `Fact: Core | Pre-push adr-refs is red for ADR-rust-traits-v1 and ADR-associated-types-v1 citations (bullet-form decisions; check-adr-refs reads only #-headings), not your fault.`
   - `Fact: Core | Files: built with $(ls …) carries newlines, and commit.nika then reads only the first line: write the paths on one line.`
   - `Fact: Core | A report without an Attribution: field gives a commit without the trailer lines.`
7. Work area facts:
   - `Fact: Rust traits | The check is traits.nika check_impls (described_impl), the default-method call is check_core_call_on.nika check_core_call_on_fallback, the impl head is emit_item.nika (self.described), and the library merge is project.rs foreign_library (2026-12-19, 69ad86698).`
   - `Fact: Rust traits | Template for tests: tests/compiler/tests/a_nikaia_type_implements_a_rust_trait.nika (crate, description and .derived hash through sha256sum, then nikaia run in app/) (2026-12-19, 69ad86698).`
