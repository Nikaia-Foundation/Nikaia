1. **Most time:** waiting on `lower-std` cycles. The first run took 4.5 min, the build plus fixpoint about 8 min, and then a second round after switching `raw` from `String` to `ref String`. The first probe also cost a retry: `probe.nika` refuses paths outside the checkout and has no way to `use yaml`.
2. **Looked up:** ADR-text-representation-v2 D36-D41, where std's Nikaia items get their contracts (hand-written in `std.contracts`), and the shape of `EitherText`/`Tier` in `text_tiers.nika`. I also checked ADR-iterator-v2 D1 (no associated types) and whether Nikaia has `impl Hash`/`impl Eq`. The brief could have named `std.contracts`, `either_text.rs` and `text_tiers.nika` `Kinds`/`Tier`.
3. **Checks run:** the probe matrix on user-program copies (callback shape, `decoded`, `ref String` variant), the new test in both settings, fails-before against HEAD's std, clippy on nikaia-std, fmt and pre-push. Wasted: the first test cycle with `raw: String`. Lowering a user copy with `ref String` first would have shown the right signature.
4. **One change to builder.md:** "a std function written in Nikaia is lowered in your user probe first with `nikaia lower F.nika`; the signature it gets there (owned vs `EitherText`) is what `std.contracts` must say".
5. **What the issue lacked:**
   - `broke I9`: about eight passes in one issue. The `Decode` pieces signature is unsettled, as are `EncodedText`'s language and its map lookup by an encoded key, and the rule type of a position.
   - `broke I11`: no files named for the tier pass, the emitter or the runtime type.
   - `knowledge: Core | std's Nikaia items need hand-written entries in crates/nikaia-std/std.contracts, matching the lowered signature.`
   - `knowledge: Core | a Nikaia fn returning a `String` param lowers that param owned; `ref String` makes the result EitherText.`
6. **Traps for the next builder:**
   - Fact: Probes | `scripts/probe.nika --file` takes only a path below the checkout (copy to `target/<dir>/`), and a probe that uses a package (`use yaml`) needs a project with `nikaia.toml`, not probe.nika.
   - Fact: Core | A test program that names `text::` needs `use std::text` (NK1117), even though `impl text::Decode` alone is accepted without it.
   - Fact: Lowering | A cut of a `ref String` parameter in std lowers as `&raw`, which clippy flags as `needless_borrow`; the lint is allowed on `mod text` in `lib.rs`.
7. **For the next builder in this area:**
   - Fact: Text tiers | Tiers are `Kinds`/`Tier` at `crates/nikaia-std/src/compiler/text_tiers.nika:28-135`; the runtime mixed type is `crates/nikaia-std/src/either_text.rs`; `text::decoded`/`Decode`/`Piece` are at the end of `crates/nikaia-std/src/text.nika` (d4bb66985, 2026-12-12).
   - Fact: Text tiers | `lower-std` after a change to `src/text.nika` took 4m35s wall (2026-12-12, on HEAD 8d44f29cb).
