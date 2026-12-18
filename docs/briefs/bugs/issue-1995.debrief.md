1. **Most turns:** finding where `fold`'s panic actually came from. It took about 8 turns to go from `panics.nika`, to the `MethodsCalled` keys, to `sync.nika`, to the entries in `std.contracts`. I first thought the methods had no entry at all. They do, but under `str::` and `text::Pos::` keys, not `String::`.
2. **Looked up:**
   - that std's library claims are in `crates/nikaia-std/std.contracts`, with keys like `str::between` and `text::Pos::forward`;
   - that a library method a function calls passes its claim on to that function through `panics_methods`;
   - ADR-374 D3, which makes `between` panic on purpose;
   - `text_pos.rs`, to see which `forward` forms can really panic.
3. **Checks:**
   - Useful: `check --bounds` on yaml, then one scratch package with six variants. That package settled the cause in a single run.
   - Wasted: the `cargo build`, since the binary was already current. The age check listed HEAD's own commit, and I read that as stale.
   - Wasted: the grep for `MethodsCalled` builders.
4. **One change:** builder.md should say: "Before you blame a pass for `panics`/`sync`/`throws`, read the callee chain in the generated `nikaia.contracts` and the library entries in `std.contracts`."
5. **What the issue lacked:**
   - `wrong I7`: it suspected `panics.nika`, but the panic comes through calls (`push_between` → `str::between`/`text::Pos::forward`). A cause marked suspected, and its settling check (the callees' ledger rows), was never run.
   - `broke I5`: the Done-when figure (`panics = false` for `fold`) contradicts the documented contract of `between`. No reference run backed it.
   - `knowledge: Probes | a function's ledger 'panics' joins its callees' entries, so the bounds report alone never shows that a function cannot panic`.
6. **Traps:**
   - Fact: Core | The binary-age check `git log --since=@$(stat ...)` can list HEAD's own commit when the binary was built right after it; a build that ends in under a second confirms the binary is current.
   - Fact: Probes | To find why a ledger says `panics = true`, put each callee into its own one-line function in a scratch package and read its row; std methods are keyed `str::NAME` and `text::Pos::NAME` in `std.contracts`.
7. **Ledger and bounds proofs:**
   - Fact: Ledger and bounds proofs | `crates/nikaia-std/src/compiler/panics.nika` uses the bounds proofs correctly: a proved index gives `panics = false` and an unproved one `true` (scratch run, 2026-11-21, HEAD 7fe501f0f).
   - Fact: Ledger and bounds proofs | `check --bounds packages/yaml/src/main.nika`: 63/63 indexes and 80/106 operations proved (2026-11-21, 7fe501f0f).
   - Fact: Ledger and bounds proofs | In `std.contracts`, `text::Pos::forward` and `str::between`/`before`/`after`/`split_at` are `panics = true`, so every caller of theirs inherits a panic; `forward(bytes:)` cannot actually panic (`text_pos.rs` `forward_bytes`).
